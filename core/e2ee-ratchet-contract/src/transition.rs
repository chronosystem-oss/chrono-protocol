/*
 * chrono-protocol
 * transition.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Public framing only. Signatures, accepted slot and old private-state authority
//! must be verified separately. No peer consent is inferred from valid framing.
use crate::{
    AccountId, CredentialBinding, Curve25519Public, Ed25519Public, Error, HeadId,
    MAX_CHALLENGE_MILLISECONDS, Nonce, OperationId, PROTOCOL_VERSION, PlanId, Profile, Result,
    ScopeId, Sha256Digest, SubidentityId, ThreadId,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const PAIRWISE_PROTOCOL: &str = "pairwise_ratchet";
pub const ROSTER_DOMAIN: &[u8] = b"SafeTap-Pairwise-SessionRoster-v1\0";
pub const PLAN_DOMAIN: &[u8] = b"SafeTap-Pairwise-TransitionPlan-v1\0";
pub const CONFIRMATION_DOMAIN: &[u8] = b"SafeTap-Pairwise-Transition-v1\0";

fn valid_long(value: u64) -> bool {
    value > 0 && value <= i64::MAX as u64
}
fn lp(output: &mut Vec<u8>, value: &str) {
    // Callers validate every length-prefixed value against a fixed name first.
    output.extend((value.len() as u16).to_be_bytes());
    output.extend(value.as_bytes());
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub user_id: AccountId,
    pub head_id: HeadId,
    pub credential: Vec<u8>,
    pub head_ed: Ed25519Public,
    pub subidentity_id: SubidentityId,
    pub sub_generation: u64,
    pub capability_revision: u64,
    pub account_ed: Ed25519Public,
    pub account_curve: Curve25519Public,
}
impl Member {
    pub fn validate(&self) -> Result<()> {
        let credential = CredentialBinding::decode(&self.credential)?;
        if self.user_id != credential.account
            || self.head_id.is_zero()
            || self.head_ed.is_zero()
            || self.subidentity_id.is_zero()
            || self.account_ed.is_zero()
            || self.account_curve.is_zero()
            || self.sub_generation != 1
            || self.capability_revision != 1
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    fn append(&self, output: &mut Vec<u8>) {
        output.extend(self.user_id.0);
        output.extend(self.head_id.0);
        output.extend(&self.credential);
        output.extend(self.head_ed.0);
        output.extend(self.subidentity_id.0);
        output.extend(self.sub_generation.to_be_bytes());
        output.extend(self.capability_revision.to_be_bytes());
        output.extend(self.account_ed.0);
        output.extend(self.account_curve.0);
    }
}

fn validate_members(
    members: &[Member; 2],
    creator_head: &HeadId,
    creator_sub: &SubidentityId,
) -> Result<()> {
    for member in members {
        member.validate()?;
    }
    let [first, second] = members;
    let a = CredentialBinding::decode(&first.credential)?;
    let b = CredentialBinding::decode(&second.credential)?;
    if first.user_id >= second.user_id
        || a.environment != b.environment
        || a.device == b.device
        || first.head_id == second.head_id
        || first.subidentity_id == second.subidentity_id
        || !members
            .iter()
            .any(|m| m.head_id == *creator_head && m.subidentity_id == *creator_sub)
    {
        return Err(Error::ScopeMismatch);
    }
    Ok(())
}
fn append_members(output: &mut Vec<u8>, members: &[Member; 2]) {
    output.push(2);
    for member in members {
        member.append(output);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SessionRoster {
    pub scope_id: ScopeId,
    pub thread_id: ThreadId,
    pub generation: u64,
    pub profile: Profile,
    pub protocol_version: u16,
    pub creator_head_id: HeadId,
    pub creator_subidentity_id: SubidentityId,
    pub members: [Member; 2],
}
impl SessionRoster {
    pub fn validate(&self) -> Result<()> {
        validate_members(
            &self.members,
            &self.creator_head_id,
            &self.creator_subidentity_id,
        )?;
        if self.scope_id.is_zero()
            || self.thread_id.is_zero()
            || !valid_long(self.generation)
            || !self.profile.is_current()
            || self.protocol_version != PROTOCOL_VERSION
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut out = ROSTER_DOMAIN.to_vec();
        out.extend(self.scope_id.0);
        out.extend(self.thread_id.0);
        out.extend(self.generation.to_be_bytes());
        lp(&mut out, self.profile.as_str());
        out.extend(self.protocol_version.to_be_bytes());
        out.extend(self.creator_head_id.0);
        out.extend(self.creator_subidentity_id.0);
        append_members(&mut out, &self.members);
        Ok(out)
    }
    pub fn digest(&self) -> Result<Sha256Digest> {
        Ok(Sha256Digest(Sha256::digest(self.canonical_bytes()?).into()))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TransitionPlan {
    pub plan_id: PlanId,
    pub thread_id: ThreadId,
    pub old_protocol: String,
    pub old_profile: Profile,
    pub old_scope_id: ScopeId,
    pub old_generation: u64,
    pub old_roster_digest: Sha256Digest,
    pub new_intent_id: ScopeId,
    pub new_generation: u64,
    pub creator_head_id: HeadId,
    pub creator_subidentity_id: SubidentityId,
    pub profile: Profile,
    pub minimum_profile: Profile,
    pub protocol_version: u16,
    pub reason: u8,
    pub nonce: Nonce,
    pub expires_milliseconds: u64,
    pub members: [Member; 2],
}
impl TransitionPlan {
    /// Old roster is public authenticated host input; matching its hash alone
    /// does not prove the host owns the corresponding old native session state.
    pub fn validate(&self, old: &SessionRoster) -> Result<()> {
        old.validate()?;
        validate_members(
            &self.members,
            &self.creator_head_id,
            &self.creator_subidentity_id,
        )?;
        if self.plan_id.is_zero()
            || self.new_intent_id.is_zero()
            || self.new_intent_id == old.scope_id
            || self.thread_id != old.thread_id
            || self.old_scope_id != old.scope_id
            || self.old_generation != old.generation
            || self.old_roster_digest != old.digest()?
            || self.old_protocol != PAIRWISE_PROTOCOL
            || self.old_profile != old.profile
            || !self.profile.is_current()
            || !self.minimum_profile.is_current()
            || self.protocol_version != PROTOCOL_VERSION
            || !valid_long(self.new_generation)
            || self.new_generation <= self.old_generation
            || !(1..=3).contains(&self.reason)
            || self.nonce.is_zero()
            || !valid_long(self.expires_milliseconds)
            || self
                .members
                .iter()
                .map(|m| m.user_id)
                .ne(old.members.iter().map(|m| m.user_id))
        {
            return Err(Error::ScopeMismatch);
        }
        let [old_first, _] = &old.members;
        let [new_first, _] = &self.members;
        let old_env = CredentialBinding::decode(&old_first.credential)?.environment;
        let new_env = CredentialBinding::decode(&new_first.credential)?.environment;
        if old_env != new_env {
            return Err(Error::ScopeMismatch);
        }
        Ok(())
    }
    pub fn validate_at(&self, old: &SessionRoster, now_milliseconds: u64) -> Result<()> {
        self.validate(old)?;
        if !valid_long(now_milliseconds) {
            return Err(Error::InvalidInput);
        }
        if self.expires_milliseconds <= now_milliseconds {
            return Err(Error::Expired);
        }
        if self.expires_milliseconds - now_milliseconds > MAX_CHALLENGE_MILLISECONDS {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    pub fn canonical_bytes(&self, old: &SessionRoster) -> Result<Vec<u8>> {
        self.validate(old)?;
        let mut out = PLAN_DOMAIN.to_vec();
        out.extend(self.plan_id.0);
        out.extend(self.thread_id.0);
        lp(&mut out, &self.old_protocol);
        lp(&mut out, self.old_profile.as_str());
        out.extend(self.old_scope_id.0);
        out.extend(self.old_generation.to_be_bytes());
        out.extend(self.old_roster_digest.0);
        out.extend(self.new_intent_id.0);
        out.extend(self.new_generation.to_be_bytes());
        out.extend(self.creator_head_id.0);
        out.extend(self.creator_subidentity_id.0);
        lp(&mut out, self.profile.as_str());
        lp(&mut out, self.minimum_profile.as_str());
        out.extend(self.protocol_version.to_be_bytes());
        out.push(self.reason);
        out.extend(self.nonce.0);
        out.extend(self.expires_milliseconds.to_be_bytes());
        append_members(&mut out, &self.members);
        Ok(out)
    }
    pub fn digest(&self, old: &SessionRoster) -> Result<Sha256Digest> {
        Ok(Sha256Digest(
            Sha256::digest(self.canonical_bytes(old)?).into(),
        ))
    }
}

/// Full plan/old roster are supplied to the signing boundary. A caller-provided
/// digest is never used in place of structural validation and recomputation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TransitionConfirmation {
    pub operation_id: OperationId,
    pub actor_head_id: HeadId,
    pub plan: TransitionPlan,
    pub old_roster: SessionRoster,
}
impl TransitionConfirmation {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.plan.validate(&self.old_roster)?;
        if self.operation_id.is_zero()
            || !self
                .plan
                .members
                .iter()
                .any(|m| m.head_id == self.actor_head_id)
        {
            return Err(Error::ScopeMismatch);
        }
        let mut out = CONFIRMATION_DOMAIN.to_vec();
        out.extend(self.operation_id.0);
        out.extend(self.actor_head_id.0);
        out.extend(self.plan.digest(&self.old_roster)?.0);
        Ok(out)
    }
}
