/*
 * chrono-protocol
 * selected_group.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Opt-in select + operation overlay, with one provider and one group load.
use super::*;

/// Provisional result. The host must commit its original DB CAS before dispatch.
/// `prepared.expected_revision` is base.revision + 1, matching the second
/// operation of legacy select -> operation; next.revision is base + 2.
pub struct GroupPrepared {
    pub prepared: Prepared,
    pub effective_binding: Option<RoutingBinding>,
}

/// Select a pinned group and apply one allowed operation without encoding an
/// intermediate secret state. Failure never publishes or mutates `base`.
pub fn evaluate_in_group(
    base: &Snapshot,
    group_id: &[u8],
    mut operation: Operation,
) -> Result<GroupPrepared> {
    match &operation {
        Operation::SendBound { .. }
        | Operation::SendBoundAttachments { .. }
        | Operation::SendBoundControl { .. }
        | Operation::ReceiveBound { .. }
        | Operation::ReceiveControl(_)
        | Operation::Update
        | Operation::MergeAcceptedCommit
        | Operation::ClearClosedCommit => {}
        Operation::KeyPackage
        | Operation::Open { .. }
        | Operation::Join { .. }
        | Operation::Send(_)
        | Operation::Receive(_)
        | Operation::SelectGroup(_) => return Err(Error::UnsupportedControl),
    }
    // The existing SelectGroup path checks the stored signer even on receive.
    let provider = base.provider()?;
    let stored_signer = read_operation_signer(base, &provider)?;
    let pin = base
        .known_groups
        .iter()
        .find(|pin| pin.group_id == group_id)
        .ok_or(Error::StateUnavailable)?;
    let mut selected = base.clone();
    selected.group_id = Some(pin.group_id.clone());
    selected.peer_identity = Some(pin.peer_identity.clone());
    selected.peer_signature = Some(pin.peer_signature.clone());
    let group = selected.group_for_operation(&provider)?;
    // Pending Open may have only the own member until accepted merge. This is
    // the identical legacy SelectGroup exception; merge checks both members.
    if group.pending_commit().is_none() {
        check_members(&group, &mut selected)?;
    }
    selected.revision = base.revision.checked_add(1).ok_or(Error::InvalidInput)?;
    selected.validate_encoded_size()?;
    let effective_binding = match &mut operation {
        Operation::SendBound { binding, .. }
        | Operation::SendBoundAttachments { binding, .. }
        | Operation::SendBoundControl { binding, .. } => {
            if binding.mls_epoch != 0 {
                return Err(Error::InvalidInput);
            }
            binding.mls_epoch = group.epoch().as_u64();
            Some(binding.clone())
        }
        // Receive binding is authenticated wire input, never an epoch template.
        Operation::ReceiveBound { .. }
        | Operation::KeyPackage
        | Operation::Open { .. }
        | Operation::Join { .. }
        | Operation::MergeAcceptedCommit
        | Operation::ClearClosedCommit
        | Operation::Send(_)
        | Operation::Receive(_)
        | Operation::ReceiveControl(_)
        | Operation::Update
        | Operation::SelectGroup(_) => None,
    };
    let prepared =
        evaluate_with_context(&selected, operation, provider, stored_signer, Some(group))?;
    Ok(GroupPrepared {
        prepared,
        effective_binding,
    })
}

/// Upper bounds for [`export_secret_in_group`]. The label names the purpose
/// (RFC 9420 §8.5: "Applications SHOULD provide a unique label").
pub const MAX_EXPORT_LABEL: usize = 64;
pub const MAX_EXPORT_CONTEXT: usize = 256;
pub const EXPORT_LENGTH: std::ops::RangeInclusive<usize> = 16..=64;

/// Read-only MLS-Exporter (RFC 9420 §8.5) of the selected group's current epoch.
/// Returns the secret and that epoch. No state is changed or returned. A group
/// with an unresolved own Commit is rejected because the epoch is ambiguous.
pub fn export_secret_in_group(
    base: &Snapshot,
    group_id: &[u8],
    label: &str,
    context: &[u8],
    length: usize,
) -> Result<(Vec<u8>, u64)> {
    if label.is_empty()
        || label.len() > MAX_EXPORT_LABEL
        || !label.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
        || context.len() > MAX_EXPORT_CONTEXT
        || !EXPORT_LENGTH.contains(&length)
    {
        return Err(Error::InvalidInput);
    }
    let provider = base.provider()?;
    let Some(pin) = base
        .known_groups
        .iter()
        .find(|pin| pin.group_id == group_id)
    else {
        return crate::roster::roster_export(base, group_id, label, context, length);
    };
    let mut selected = base.clone();
    selected.group_id = Some(pin.group_id.clone());
    selected.peer_identity = Some(pin.peer_identity.clone());
    selected.peer_signature = Some(pin.peer_signature.clone());
    let group = selected.group_for_operation(&provider)?;
    if group.pending_commit().is_some() {
        return Err(Error::UnsupportedControl);
    }
    check_members(&group, &mut selected)?;
    let secret = group
        .export_secret(provider.crypto(), label, context, length)
        .map_err(|_| Error::CryptoRejected)?;
    Ok((secret, group.epoch().as_u64()))
}
