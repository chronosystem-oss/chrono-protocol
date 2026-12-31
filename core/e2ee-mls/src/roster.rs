/*
 * chrono-protocol
 * roster.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/05.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Multi-member MLS groups ("roster groups"), kept apart from the pairwise path.
//!
//! The pairwise operations and their single-peer checks are unchanged. A roster
//! group pins every other member's credential and signature key. The caller (the
//! application's authentication service) decides who belongs: joins and received
//! membership Commits are accepted only when the MLS roster equals the expected
//! roster exactly (RFC 9750 §3.5, §6.1). Ordering of concurrent Commits is the
//! delivery service's job (RFC 9750 §5.2.1).
use super::*;
use openmls::prelude::ProposalType;

/// Members including the local member. This is a budget of this library, not a limit of
/// MLS: it bounds the Commits and Welcomes (`MAX_ROSTER_WIRE`) and the stored state.
#[cfg(not(feature = "large-roster"))]
pub const MAX_ROSTER_MEMBERS: usize = 1000;
/// Raised budget of the `large-roster` feature (examples/large_group, tests/large_group.rs).
#[cfg(feature = "large-roster")]
pub const MAX_ROSTER_MEMBERS: usize = 10_000;

/// A Commit or Welcome of a roster group. Hybrid KEM keys are 1216 bytes, so inviting 999
/// members at once takes 2.7 MB each way. Application messages keep the 1 MiB `MAX_WIRE`.
#[cfg(not(feature = "large-roster"))]
pub const MAX_ROSTER_WIRE: usize = 4 * 1024 * 1024;
#[cfg(feature = "large-roster")]
pub const MAX_ROSTER_WIRE: usize = 64 * 1024 * 1024;

/// A pinned member: MLS basic credential and its Ed25519 signature key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterMember {
    pub identity: Vec<u8>,
    pub signature_public: Vec<u8>,
}

/// A member to add, with the KeyPackage the application obtained for it.
pub struct RosterInvite {
    pub member: RosterMember,
    pub key_package: Vec<u8>,
}

impl Drop for RosterInvite {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.key_package.zeroize();
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Persisted roster of one group. `members` excludes the local member and is
/// empty only for a created group whose first Commit is not yet accepted.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RosterPin {
    pub(crate) group_id: Vec<u8>,
    pub(crate) members: Vec<RosterMember>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pending: Option<Vec<RosterMember>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) removed: bool,
}

/// Result of a roster operation. `members` is the roster after the operation
/// (pending roster for an unmerged own Commit); `sender` is set on receive.
pub struct RosterPrepared {
    pub prepared: Prepared,
    pub members: Vec<RosterMember>,
    pub removed: bool,
    pub sender: Option<Vec<u8>>,
}

fn sorted(mut members: Vec<RosterMember>) -> Vec<RosterMember> {
    members.sort();
    members
}

/// Validates a roster that excludes the local member.
pub(crate) fn validate_members(
    own_identity: &[u8],
    members: &[RosterMember],
    allow_empty: bool,
) -> Result<()> {
    let own = CredentialBinding::decode(own_identity)?;
    if (!allow_empty && members.is_empty()) || members.len() + 1 > MAX_ROSTER_MEMBERS {
        return Err(Error::InvalidInput);
    }
    let mut identities = std::collections::BTreeSet::new();
    let mut accounts = std::collections::BTreeSet::new();
    for member in members {
        let peer = CredentialBinding::decode(&member.identity)?;
        if member.signature_public.len() != 32
            || peer.environment != own.environment
            || peer.account == own.account
            || !identities.insert(member.identity.as_slice())
            || !accounts.insert(peer.account)
        {
            return Err(Error::UnexpectedMembers);
        }
    }
    Ok(())
}

impl Snapshot {
    fn roster_pin(&self, group_id: &[u8]) -> Result<&RosterPin> {
        self.rosters
            .iter()
            .find(|pin| pin.group_id == group_id)
            .ok_or(Error::StateUnavailable)
    }
    fn roster_pin_mut(&mut self, group_id: &[u8]) -> Result<&mut RosterPin> {
        Arc::make_mut(&mut self.rosters)
            .iter_mut()
            .find(|pin| pin.group_id == group_id)
            .ok_or(Error::StateUnavailable)
    }
    fn group_id_free(&self, group_id: &[u8]) -> Result<()> {
        if group_id.len() != 16
            || group_id.iter().all(|b| *b == 0)
            || self.known_groups.len() + self.rosters.len() >= crate::MAX_CONVERSATIONS
            || self.known_groups.iter().any(|pin| pin.group_id == group_id)
            || self.rosters.iter().any(|pin| pin.group_id == group_id)
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
}

/// Every other member of `group`, after checking the local leaf and credentials.
fn actual_members(group: &MlsGroup, base: &Snapshot) -> Result<Vec<RosterMember>> {
    if group.ciphersuite() != SUITE {
        return Err(Error::CryptoRejected);
    }
    let mut own = 0usize;
    let mut others = Vec::new();
    for member in group.members() {
        if member.credential.credential_type() != CredentialType::Basic {
            return Err(Error::UnexpectedMembers);
        }
        let identity = member.credential.serialized_content().to_vec();
        if identity == base.identity {
            if member.signature_key != base.signature_public {
                return Err(Error::UnexpectedMembers);
            }
            own += 1;
        } else {
            others.push(RosterMember {
                identity,
                signature_public: member.signature_key,
            });
        }
    }
    if own != 1 || others.len() + 1 > MAX_ROSTER_MEMBERS {
        return Err(Error::UnexpectedMembers);
    }
    Ok(sorted(others))
}

struct Context {
    provider: ProfileProvider,
    signer: SignatureKeyPair,
    next: Snapshot,
}

fn context(base: &Snapshot) -> Result<Context> {
    let provider = base.provider()?;
    let signer = read_operation_signer(base, &provider)?;
    let mut next = base.clone();
    next.group_hint = group_hint::empty();
    next.signer_hint = signer_hint::empty();
    Ok(Context {
        provider,
        signer,
        next,
    })
}

fn load(provider: &ProfileProvider, group_id: &[u8]) -> Result<MlsGroup> {
    let group = MlsGroup::load(provider.storage(), &GroupId::from_slice(group_id))
        .map_err(|_| Error::StateUnavailable)?
        .ok_or(Error::StateUnavailable)?;
    if group.ciphersuite() != SUITE {
        return Err(Error::CryptoRejected);
    }
    Ok(group)
}

/// Join configuration of a roster group. Equal to the creator's configuration
/// (`roster_open`): every member's Welcome carries the ratchet tree, so a member
/// who joined by Welcome can add others (OpenMLS reads this flag from the group).
pub(crate) fn join_config() -> MlsGroupJoinConfig {
    MlsGroupJoinConfig::builder()
        .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
        .use_ratchet_tree_extension(true)
        .max_past_epochs(crate::MAX_PAST_EPOCHS)
        .build()
}

fn credential(base: &Snapshot) -> CredentialWithKey {
    CredentialWithKey {
        credential: BasicCredential::new(base.identity.clone()).into(),
        signature_key: base.signature_public.clone().into(),
    }
}

fn serialize(message: MlsMessageOut, limit: usize) -> Result<Vec<u8>> {
    let bytes = message
        .tls_serialize_detached()
        .map_err(|_| Error::InvalidInput)?;
    if bytes.len() > limit {
        return Err(Error::InvalidInput);
    }
    Ok(bytes)
}

/// Commit or message wire, Welcome and plaintext produced by one operation.
type Outputs = (Option<Vec<u8>>, Option<Vec<u8>>, Option<Vec<u8>>);

fn finish(
    base: &Snapshot,
    mut cx: Context,
    group: Option<&MlsGroup>,
    outputs: Outputs,
    members: Vec<RosterMember>,
    removed: bool,
    sender: Option<Vec<u8>>,
) -> Result<RosterPrepared> {
    let (wire, welcome, plaintext) = outputs;
    let epoch = group.map(|group| group.epoch().as_u64());
    cx.next.kv = export(cx.provider)?;
    cx.next.revision = base.revision.checked_add(1).ok_or(Error::InvalidInput)?;
    cx.next.validate_encoded_size()?;
    Ok(RosterPrepared {
        prepared: Prepared {
            expected_revision: base.revision,
            epoch,
            next: cx.next,
            wire,
            welcome,
            plaintext,
            attachments: None,
            control: None,
            report: None,
        },
        members,
        removed,
        sender,
    })
}

fn verified_packages(
    base: &Snapshot,
    invites: &[RosterInvite],
    provider: &ProfileProvider,
) -> Result<Vec<KeyPackage>> {
    let mut packages = Vec::with_capacity(invites.len());
    for invite in invites {
        verify_key_package(
            &invite.key_package,
            &invite.member.identity,
            &invite.member.signature_public,
        )?;
        let package = KeyPackageIn::tls_deserialize_exact(&invite.key_package)
            .map_err(|_| Error::InvalidInput)?
            .validate(provider.crypto(), ProtocolVersion::Mls10)
            .map_err(|_| Error::CryptoRejected)?;
        if package.leaf_node().credential().serialized_content() == base.identity.as_slice() {
            return Err(Error::UnexpectedMembers);
        }
        packages.push(package);
    }
    Ok(packages)
}

/// Creates a group with the invited members. The Commit stays pending until
/// the delivery service accepts it (`roster_merge`) or rejects it (`roster_clear`).
pub fn roster_open(
    base: &Snapshot,
    group_id: &[u8],
    invites: &[RosterInvite],
) -> Result<RosterPrepared> {
    base.group_id_free(group_id)?;
    let members: Vec<RosterMember> = invites.iter().map(|invite| invite.member.clone()).collect();
    validate_members(&base.identity, &members, false)?;
    let mut cx = context(base)?;
    let packages = verified_packages(base, invites, &cx.provider)?;
    let signer = cx.signer.operation_signer();
    let config = MlsGroupCreateConfig::builder()
        .ciphersuite(SUITE)
        .capabilities(leaf_capabilities())
        .use_ratchet_tree_extension(true)
        .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
        .max_past_epochs(crate::MAX_PAST_EPOCHS)
        .build();
    let mut group = MlsGroup::new_with_group_id(
        &cx.provider,
        &signer,
        &config,
        GroupId::from_slice(group_id),
        credential(base),
    )
    .map_err(|_| Error::CryptoRejected)?;
    let (commit, welcome, _) = group
        .add_members(&cx.provider, &signer, &packages)
        .map_err(|_| Error::CryptoRejected)?;
    drop(signer);
    let members = sorted(members);
    Arc::make_mut(&mut cx.next.rosters).push(RosterPin {
        group_id: group_id.to_vec(),
        members: Vec::new(),
        pending: Some(members.clone()),
        removed: false,
    });
    let outputs = (
        Some(serialize(commit, MAX_ROSTER_WIRE)?),
        Some(serialize(welcome, MAX_ROSTER_WIRE)?),
        None,
    );
    finish(base, cx, Some(&group), outputs, members, false, None)
}

/// Joins from a Welcome. `expected` is every other member, including the inviter.
pub fn roster_join(
    base: &Snapshot,
    group_id: &[u8],
    welcome: &[u8],
    expected: &[RosterMember],
) -> Result<RosterPrepared> {
    base.group_id_free(group_id)?;
    validate_members(&base.identity, expected, false)?;
    if welcome.is_empty() || welcome.len() > MAX_ROSTER_WIRE {
        return Err(Error::InvalidInput);
    }
    let mut cx = context(base)?;
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "MlsMessageBodyIn is an openmls enum; only a Welcome is accepted and any variant openmls adds must stay rejected"
    )]
    let invitation = match MlsMessageIn::tls_deserialize_exact(welcome)
        .map_err(|_| Error::InvalidInput)?
        .extract()
    {
        MlsMessageBodyIn::Welcome(welcome) => welcome,
        _ => return Err(Error::InvalidInput),
    };
    let group = StagedWelcome::new_from_welcome(&cx.provider, &join_config(), invitation, None)
        .map_err(|_| Error::CryptoRejected)?
        .into_group(&cx.provider)
        .map_err(|_| Error::CryptoRejected)?;
    let expected = sorted(expected.to_vec());
    if group.group_id().as_slice() != group_id || actual_members(&group, base)? != expected {
        return Err(Error::UnexpectedMembers);
    }
    Arc::make_mut(&mut cx.next.rosters).push(RosterPin {
        group_id: group_id.to_vec(),
        members: expected.clone(),
        pending: None,
        removed: false,
    });
    finish(
        base,
        cx,
        Some(&group),
        (None, None, None),
        expected,
        false,
        None,
    )
}

fn active_group(
    base: &Snapshot,
    cx: &Context,
    group_id: &[u8],
    allow_pending: bool,
) -> Result<MlsGroup> {
    let pin = base.roster_pin(group_id)?;
    if pin.removed || pin.members.is_empty() || (!allow_pending && pin.pending.is_some()) {
        return Err(Error::StateUnavailable);
    }
    let group = load(&cx.provider, group_id)?;
    if (!allow_pending && group.pending_commit().is_some())
        || actual_members(&group, base)? != pin.members
    {
        return Err(Error::UnexpectedMembers);
    }
    Ok(group)
}

/// Adds members; the Commit and Welcome stay pending until merge or clear.
pub fn roster_add(
    base: &Snapshot,
    group_id: &[u8],
    invites: &[RosterInvite],
) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let mut group = active_group(base, &cx, group_id, false)?;
    let current = base.roster_pin(group_id)?.members.clone();
    let mut after = current.clone();
    after.extend(invites.iter().map(|invite| invite.member.clone()));
    if invites.is_empty() {
        return Err(Error::InvalidInput);
    }
    validate_members(&base.identity, &after, false)?;
    let packages = verified_packages(base, invites, &cx.provider)?;
    // Groups joined before the join config carried the ratchet tree extension would
    // send a Welcome without the tree, which the new member cannot join from. The
    // update goes to the operation-local overlay and persists only on success.
    if group.configuration() != &join_config() {
        group
            .set_configuration(cx.provider.storage(), &join_config())
            .map_err(|_| Error::StateUnavailable)?;
    }
    let signer = cx.signer.operation_signer();
    let (commit, welcome, _) = group
        .add_members(&cx.provider, &signer, &packages)
        .map_err(|_| Error::CryptoRejected)?;
    drop(signer);
    let after = sorted(after);
    cx.next.roster_pin_mut(group_id)?.pending = Some(after.clone());
    let outputs = (
        Some(serialize(commit, MAX_ROSTER_WIRE)?),
        Some(serialize(welcome, MAX_ROSTER_WIRE)?),
        None,
    );
    finish(base, cx, Some(&group), outputs, after, false, None)
}

/// Removes members (with an UpdatePath, RFC 9420 §12.4). The local member cannot
/// remove itself (RFC 9420 §12.2); a leaving member is removed by another member.
pub fn roster_remove(
    base: &Snapshot,
    group_id: &[u8],
    removed: &[RosterMember],
) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let mut group = active_group(base, &cx, group_id, false)?;
    let current = base.roster_pin(group_id)?.members.clone();
    let mut indices = Vec::with_capacity(removed.len());
    for target in removed {
        if !current.contains(target) || removed.iter().filter(|other| *other == target).count() != 1
        {
            return Err(Error::UnexpectedMembers);
        }
        let index = group
            .members()
            .find(|member| {
                member.credential.serialized_content() == target.identity.as_slice()
                    && member.signature_key == target.signature_public
            })
            .map(|member| member.index)
            .ok_or(Error::UnexpectedMembers)?;
        indices.push(index);
    }
    let after: Vec<RosterMember> = current
        .into_iter()
        .filter(|member| !removed.contains(member))
        .collect();
    validate_members(&base.identity, &after, false)?;
    let signer = cx.signer.operation_signer();
    let (commit, _, _) = group
        .remove_members(&cx.provider, &signer, &indices)
        .map_err(|_| Error::CryptoRejected)?;
    drop(signer);
    cx.next.roster_pin_mut(group_id)?.pending = Some(after.clone());
    finish(
        base,
        cx,
        Some(&group),
        (Some(serialize(commit, MAX_ROSTER_WIRE)?), None, None),
        after,
        false,
        None,
    )
}

/// Own key update (PCS). The roster is unchanged.
pub fn roster_update(base: &Snapshot, group_id: &[u8]) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let mut group = active_group(base, &cx, group_id, false)?;
    let members = base.roster_pin(group_id)?.members.clone();
    let signer = cx.signer.operation_signer();
    let (commit, _, _) = group
        .self_update(&cx.provider, &signer, LeafNodeParameters::default())
        .map_err(|_| Error::CryptoRejected)?
        .into_contents();
    drop(signer);
    cx.next.roster_pin_mut(group_id)?.pending = Some(members.clone());
    finish(
        base,
        cx,
        Some(&group),
        (Some(serialize(commit, MAX_ROSTER_WIRE)?), None, None),
        members,
        false,
        None,
    )
}

/// The delivery service accepted the own pending Commit.
pub fn roster_merge(base: &Snapshot, group_id: &[u8]) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let pin = base.roster_pin(group_id)?;
    let pending = pin.pending.clone().ok_or(Error::StateUnavailable)?;
    if pin.removed {
        return Err(Error::StateUnavailable);
    }
    let mut group = load(&cx.provider, group_id)?;
    group.pending_commit().ok_or(Error::StateUnavailable)?;
    group
        .merge_pending_commit(&cx.provider)
        .map_err(|_| Error::CryptoRejected)?;
    crate::keep_past_epochs(&mut group, &cx.provider)?;
    if actual_members(&group, base)? != pending {
        return Err(Error::UnexpectedMembers);
    }
    let pin = cx.next.roster_pin_mut(group_id)?;
    pin.members = pending.clone();
    pin.pending = None;
    finish(
        base,
        cx,
        Some(&group),
        (None, None, None),
        pending,
        false,
        None,
    )
}

/// The delivery service rejected the own pending Commit. A created group whose
/// first Commit was never accepted is deleted; otherwise the roster is unchanged.
pub fn roster_clear(base: &Snapshot, group_id: &[u8]) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let pin = base.roster_pin(group_id)?;
    if pin.pending.is_none() || pin.removed {
        return Err(Error::StateUnavailable);
    }
    let members = pin.members.clone();
    let mut group = load(&cx.provider, group_id)?;
    group.pending_commit().ok_or(Error::StateUnavailable)?;
    if members.is_empty() {
        group
            .delete(cx.provider.storage())
            .map_err(|_| Error::StateUnavailable)?;
        crate::remove_past_epochs(&cx.provider, group_id)?;
        Arc::make_mut(&mut cx.next.rosters).retain(|pin| pin.group_id != group_id);
        return finish(base, cx, None, (None, None, None), members, false, None);
    }
    group
        .clear_pending_commit(cx.provider.storage())
        .map_err(|_| Error::CryptoRejected)?;
    cx.next.roster_pin_mut(group_id)?.pending = None;
    finish(
        base,
        cx,
        Some(&group),
        (None, None, None),
        members,
        false,
        None,
    )
}

/// Deletes a roster group's MLS state and pin: after the local member was
/// removed (RFC 9420 §12.4.2), or when the application has finished with the
/// group. An own pending Commit must be merged or cleared first.
pub fn roster_retire(base: &Snapshot, group_id: &[u8]) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let pin = base.roster_pin(group_id)?;
    if pin.pending.is_some() {
        return Err(Error::UnsupportedControl);
    }
    let members = pin.members.clone();
    let mut group = load(&cx.provider, group_id)?;
    if group.pending_commit().is_some() {
        return Err(Error::UnsupportedControl);
    }
    group
        .delete(cx.provider.storage())
        .map_err(|_| Error::StateUnavailable)?;
    crate::remove_past_epochs(&cx.provider, group_id)?;
    Arc::make_mut(&mut cx.next.rosters).retain(|pin| pin.group_id != group_id);
    finish(base, cx, None, (None, None, None), members, false, None)
}

fn incoming(wire: &[u8], limit: usize) -> Result<ProtocolMessage> {
    if wire.is_empty() || wire.len() > limit {
        return Err(Error::InvalidInput);
    }
    MlsMessageIn::tls_deserialize_exact(wire)
        .map_err(|_| Error::InvalidInput)?
        .try_into_protocol_message()
        .map_err(|_| Error::InvalidInput)
}

/// The sender must be a pinned member with its pinned signature key.
fn pinned_sender(group: &MlsGroup, sender: &Sender, members: &[RosterMember]) -> Result<Vec<u8>> {
    let Sender::Member(index) = sender else {
        return Err(Error::UnexpectedMembers);
    };
    let member = group.member_at(*index).ok_or(Error::UnexpectedMembers)?;
    let pinned = RosterMember {
        identity: member.credential.serialized_content().to_vec(),
        signature_public: member.signature_key,
    };
    if !members.contains(&pinned) {
        return Err(Error::UnexpectedMembers);
    }
    Ok(pinned.identity)
}

/// Processes another member's Commit. Only Add and Remove proposals (or an
/// empty Commit with an UpdatePath) are accepted, and the resulting roster must
/// equal `expected`. A Commit that removes the local member marks the group removed.
pub fn roster_receive_control(
    base: &Snapshot,
    group_id: &[u8],
    wire: &[u8],
    expected: &[RosterMember],
) -> Result<RosterPrepared> {
    let mut cx = context(base)?;
    let mut group = active_group(base, &cx, group_id, false)?;
    let members = base.roster_pin(group_id)?.members.clone();
    let processed = group
        .process_message(&cx.provider, incoming(wire, MAX_ROSTER_WIRE)?)
        .map_err(|_| Error::CryptoRejected)?;
    let sender = pinned_sender(&group, processed.sender(), &members)?;
    let ProcessedMessageContent::StagedCommitMessage(commit) = processed.into_content() else {
        return Err(Error::UnsupportedControl);
    };
    let mut proposals = 0usize;
    for queued in commit.queued_proposals() {
        proposals += 1;
        if !matches!(
            queued.proposal().proposal_type(),
            ProposalType::Add | ProposalType::Remove
        ) {
            return Err(Error::UnsupportedControl);
        }
    }
    if proposals == 0 && commit.update_path_leaf_node().is_none() {
        return Err(Error::UnsupportedControl);
    }
    if commit.self_removed() {
        group
            .merge_staged_commit(&cx.provider, *commit)
            .map_err(|_| Error::CryptoRejected)?;
        cx.next.roster_pin_mut(group_id)?.removed = true;
        return finish(
            base,
            cx,
            Some(&group),
            (None, None, None),
            members,
            true,
            Some(sender),
        );
    }
    validate_members(&base.identity, expected, false)?;
    group
        .merge_staged_commit(&cx.provider, *commit)
        .map_err(|_| Error::CryptoRejected)?;
    crate::keep_past_epochs(&mut group, &cx.provider)?;
    let after = sorted(expected.to_vec());
    if actual_members(&group, base)? != after {
        return Err(Error::UnexpectedMembers);
    }
    cx.next.roster_pin_mut(group_id)?.members = after.clone();
    finish(
        base,
        cx,
        Some(&group),
        (None, None, None),
        after,
        false,
        Some(sender),
    )
}

/// Encrypts an application message to every current member.
pub fn roster_send(base: &Snapshot, group_id: &[u8], body: &[u8]) -> Result<RosterPrepared> {
    if body.len() > MAX_BODY {
        return Err(Error::InvalidInput);
    }
    let cx = context(base)?;
    let mut group = active_group(base, &cx, group_id, false)?;
    let members = base.roster_pin(group_id)?.members.clone();
    let signer = cx.signer.operation_signer();
    let message = group
        .create_message(&cx.provider, &signer, body)
        .map_err(|_| Error::CryptoRejected)?;
    drop(signer);
    finish(
        base,
        cx,
        Some(&group),
        (Some(serialize(message, MAX_WIRE)?), None, None),
        members,
        false,
        None,
    )
}

/// Decrypts an application message from a pinned member.
pub fn roster_receive(base: &Snapshot, group_id: &[u8], wire: &[u8]) -> Result<RosterPrepared> {
    let cx = context(base)?;
    let mut group = active_group(base, &cx, group_id, false)?;
    let members = base.roster_pin(group_id)?.members.clone();
    let processed = group
        .process_message(&cx.provider, incoming(wire, MAX_WIRE)?)
        .map_err(|_| Error::CryptoRejected)?;
    let sender = pinned_sender(&group, processed.sender(), &members)?;
    let ProcessedMessageContent::ApplicationMessage(body) = processed.into_content() else {
        return Err(Error::UnsupportedControl);
    };
    let plaintext = Some(body.into_bytes());
    finish(
        base,
        cx,
        Some(&group),
        (None, None, plaintext),
        members,
        false,
        Some(sender),
    )
}

/// Read-only exporter for a roster group (e.g. call media keys).
pub(crate) fn roster_export(
    base: &Snapshot,
    group_id: &[u8],
    label: &str,
    context_bytes: &[u8],
    length: usize,
) -> Result<(Vec<u8>, u64)> {
    let provider = base.provider()?;
    let pin = base.roster_pin(group_id)?;
    if pin.removed || pin.members.is_empty() {
        return Err(Error::StateUnavailable);
    }
    let group = load(&provider, group_id)?;
    if group.pending_commit().is_some() {
        return Err(Error::UnsupportedControl);
    }
    if actual_members(&group, base)? != pin.members {
        return Err(Error::UnexpectedMembers);
    }
    let secret = group
        .export_secret(provider.crypto(), label, context_bytes, length)
        .map_err(|_| Error::CryptoRejected)?;
    Ok((secret, group.epoch().as_u64()))
}

/// Decode-time checks of persisted roster pins.
pub(crate) fn validate_pins(state: &Snapshot) -> Result<()> {
    if state.known_groups.len() + state.rosters.len() > crate::MAX_CONVERSATIONS {
        return Err(Error::InvalidInput);
    }
    let mut ids: std::collections::BTreeSet<&[u8]> = state
        .known_groups
        .iter()
        .map(|pin| pin.group_id.as_slice())
        .collect();
    for pin in state.rosters.iter() {
        if pin.group_id.len() != 16
            || pin.group_id.iter().all(|b| *b == 0)
            || !ids.insert(pin.group_id.as_slice())
        {
            return Err(Error::InvalidInput);
        }
        if pin.members.is_empty() && pin.pending.is_none() {
            return Err(Error::InvalidInput);
        }
        validate_members(&state.identity, &pin.members, true)?;
        if let Some(pending) = &pin.pending {
            validate_members(&state.identity, pending, false)?;
            if *pending != sorted(pending.clone()) {
                return Err(Error::InvalidInput);
            }
        }
        if pin.members != sorted(pin.members.clone()) {
            return Err(Error::InvalidInput);
        }
    }
    Ok(())
}

/// Test-only access to a roster group's stored join configuration.
#[cfg(test)]
pub(crate) fn stored_join_config(base: &Snapshot, group_id: &[u8]) -> Result<MlsGroupJoinConfig> {
    Ok(load(&base.provider()?, group_id)?.configuration().clone())
}

/// Test-only: rewrites a roster group's stored join configuration, to recreate
/// states written by earlier versions.
#[cfg(test)]
pub(crate) fn with_stored_join_config(
    base: &Snapshot,
    group_id: &[u8],
    config: &MlsGroupJoinConfig,
) -> Result<Snapshot> {
    let provider = base.provider()?;
    let mut group = load(&provider, group_id)?;
    group
        .set_configuration(provider.storage(), config)
        .map_err(|_| Error::StateUnavailable)?;
    let mut next = base.clone();
    next.group_hint = group_hint::empty();
    next.kv = export(provider)?;
    Ok(next)
}
