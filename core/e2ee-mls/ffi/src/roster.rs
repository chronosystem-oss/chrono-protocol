/*
 * chrono-protocol
 * roster.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Multi-member group operations (`roster_*`, chrono_protocol_mls::roster).

use crate::limits::{MAX_GROUP_ID, MAX_IDENTITY, MAX_WIRE, ROSTER_PUBLIC_KEY_LEN};
use crate::operation::Roster;
use crate::{encode_state, failure, take, Request, Response, RosterMemberOut};
use chrono_protocol_mls::roster as r;
use chrono_protocol_mls::{Error, Snapshot};
use zeroize::Zeroizing;

fn members(request: &mut Request, with_packages: bool) -> Result<Vec<r::RosterInvite>, Error> {
    let list = request.roster.take().ok_or(Error::InvalidInput)?;
    if list.len() >= r::MAX_ROSTER_MEMBERS {
        return Err(Error::InvalidInput);
    }
    let mut out = Vec::with_capacity(list.len());
    for mut item in list {
        if item.identity.is_empty()
            || item.identity.len() > MAX_IDENTITY
            || item.public_key.len() != ROSTER_PUBLIC_KEY_LEN
            || item.key_package.is_some() != with_packages
        {
            return Err(Error::InvalidInput);
        }
        let key_package = match item.key_package.take() {
            Some(bytes) if bytes.is_empty() || bytes.len() > MAX_WIRE => {
                return Err(Error::InvalidInput)
            }
            Some(bytes) => bytes,
            None => Vec::new(),
        };
        out.push(r::RosterInvite {
            member: r::RosterMember {
                identity: std::mem::take(&mut item.identity),
                signature_public: std::mem::take(&mut item.public_key),
            },
            key_package,
        });
    }
    Ok(out)
}

/// The pinned members only (the KeyPackages are not needed).
fn pins(invites: &[r::RosterInvite]) -> Vec<r::RosterMember> {
    invites.iter().map(|invite| invite.member.clone()).collect()
}

pub(crate) fn run(
    operation: Roster,
    base: &Snapshot,
    request: &mut Request,
) -> Result<Response, Error> {
    let group_id = take(&mut request.group_id, MAX_GROUP_ID, true)?;
    let prepared = match operation {
        Roster::Open => r::roster_open(base, &group_id, &members(request, true)?)?,
        Roster::Add => r::roster_add(base, &group_id, &members(request, true)?)?,
        Roster::Join => {
            let expected = pins(&members(request, false)?);
            r::roster_join(
                base,
                &group_id,
                &take(&mut request.welcome, r::MAX_ROSTER_WIRE, true)?,
                &expected,
            )?
        }
        Roster::Remove => r::roster_remove(base, &group_id, &pins(&members(request, false)?))?,
        Roster::ReceiveControl => {
            let expected = pins(&members(request, false)?);
            r::roster_receive_control(
                base,
                &group_id,
                &take(&mut request.wire, r::MAX_ROSTER_WIRE, true)?,
                &expected,
            )?
        }
        Roster::Update => r::roster_update(base, &group_id)?,
        Roster::Merge => r::roster_merge(base, &group_id)?,
        Roster::Clear => r::roster_clear(base, &group_id)?,
        Roster::Retire => r::roster_retire(base, &group_id)?,
        Roster::Send => {
            // The plaintext leaves the zeroizing request here; keep it wiped on drop.
            let body = Zeroizing::new(take(&mut request.body, MAX_WIRE, false)?);
            r::roster_send(base, &group_id, &body)?
        }
        Roster::Receive => {
            r::roster_receive(base, &group_id, &take(&mut request.wire, MAX_WIRE, true)?)?
        }
    };
    let mut response = failure(0);
    response.state = Some(encode_state(&prepared.prepared.next)?);
    response.wire = prepared.prepared.wire;
    response.welcome = prepared.prepared.welcome;
    response.plaintext = prepared.prepared.plaintext;
    response.epoch = prepared.prepared.epoch;
    response.identity = prepared.sender;
    response.removed = Some(prepared.removed);
    response.members = Some(
        prepared
            .members
            .into_iter()
            .map(|member| RosterMemberOut {
                identity: member.identity,
                public_key: member.signature_public,
            })
            .collect(),
    );
    Ok(response)
}
