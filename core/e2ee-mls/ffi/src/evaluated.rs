/*
 * chrono-protocol
 * evaluated.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! MLS evaluations: on the selected group, on a named group (`group_*`), or on a
//! new two-member group (`open`/`join`, optionally with a pinned peer key).

use crate::limits::{
    MAX_CONTROL_BODY, MAX_GROUP_ID, MAX_IDENTITY, MAX_NEW_GROUP_ID, MAX_PUBLIC_KEY, MAX_WIRE,
};
use crate::operation::Evaluated;
use crate::{encode_state, failure, take, Request, Response};
use chrono_protocol_mls::{evaluate, evaluate_pinned, Error, Operation, Snapshot};

/// The library operation, with its fields moved out of the request.
fn operation(name: Evaluated, request: &mut Request) -> Result<Operation, Error> {
    Ok(match name {
        Evaluated::KeyPackage => Operation::KeyPackage,
        Evaluated::Open | Evaluated::OpenPinned => Operation::Open {
            group_id: take(&mut request.group_id, MAX_NEW_GROUP_ID, true)?,
            peer_identity: take(&mut request.peer_identity, MAX_IDENTITY, true)?,
            key_package: take(&mut request.key_package, MAX_WIRE, true)?,
        },
        Evaluated::Join | Evaluated::JoinPinned => Operation::Join {
            group_id: take(&mut request.group_id, MAX_NEW_GROUP_ID, true)?,
            peer_identity: take(&mut request.peer_identity, MAX_IDENTITY, true)?,
            welcome: take(&mut request.welcome, MAX_WIRE, true)?,
        },
        Evaluated::Merge => Operation::MergeAcceptedCommit,
        Evaluated::Clear => Operation::ClearClosedCommit,
        Evaluated::Send => Operation::Send(take(&mut request.body, MAX_WIRE, false)?),
        Evaluated::Receive => Operation::Receive(take(&mut request.wire, MAX_WIRE, true)?),
        Evaluated::ReceiveControl => {
            Operation::ReceiveControl(take(&mut request.wire, MAX_WIRE, true)?)
        }
        Evaluated::SendBound => Operation::SendBound {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            body: take(&mut request.body, MAX_WIRE, false)?,
        },
        Evaluated::SendBoundAttachments => Operation::SendBoundAttachments {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            body: take(&mut request.body, MAX_WIRE, false)?,
            attachments: request.attachments.take().ok_or(Error::InvalidInput)?,
        },
        Evaluated::SendBoundControl => Operation::SendBoundControl {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            body: take(&mut request.body, MAX_CONTROL_BODY, false)?,
            attachments: request.attachments.take().ok_or(Error::InvalidInput)?,
            control: request.control.take().ok_or(Error::InvalidInput)?,
        },
        Evaluated::ReceiveBound => Operation::ReceiveBound {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            wire: take(&mut request.wire, MAX_WIRE, true)?,
        },
        Evaluated::Update => Operation::Update,
        Evaluated::SelectGroup => {
            Operation::SelectGroup(take(&mut request.group_id, MAX_GROUP_ID, true)?)
        }
    })
}

/// `group`: the group named by a `group_*` request, already taken from it.
pub(crate) fn run(
    name: Evaluated,
    base: &Snapshot,
    request: &mut Request,
    group: Option<Vec<u8>>,
) -> Result<Response, Error> {
    let operation = operation(name, request)?;
    let (prepared, effective_binding) = if let Some(group_id) = group.as_deref() {
        let grouped = chrono_protocol_mls::evaluate_in_group(base, group_id, operation)?;
        (grouped.prepared, grouped.effective_binding)
    } else if name.is_pinned() {
        (
            evaluate_pinned(
                base,
                operation,
                &take(&mut request.public_key, MAX_PUBLIC_KEY, true)?,
            )?,
            None,
        )
    } else {
        (evaluate(base, operation)?, None)
    };
    // Every returned state uses the compact codec (about a third of the JSON
    // size). Readers still accept both validated formats, so JSON states written
    // by earlier versions stay readable and earlier readers accept this output.
    let mut response = failure(0);
    response.state = Some(encode_state(&prepared.next)?);
    response.attachments = prepared.attachments;
    response.control = prepared.control;
    response.wire = prepared.wire;
    response.welcome = prepared.welcome;
    response.plaintext = prepared.plaintext;
    response.epoch = prepared.epoch;
    response.effective_binding = effective_binding;
    response.report_nonce = prepared.report.as_ref().map(|(nonce, _)| nonce.clone());
    response.report_signature = prepared
        .report
        .as_ref()
        .map(|(_, signature)| signature.clone());
    Ok(response)
}
