/*
 * chrono-protocol
 * chrono.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! The SDK member under test: public roster operations only.
use crate::{Peer, Pin, GROUP};
use chrono_protocol_mls::{evaluate, export_secret_in_group, roster::*, Operation, Snapshot};

pub struct Chrono {
    state: Snapshot,
}

impl Chrono {
    pub fn new(identity: &[u8]) -> Self {
        Self {
            state: Snapshot::bootstrap(identity).unwrap(),
        }
    }
    fn adopt(&mut self, prepared: RosterPrepared) -> chrono_protocol_mls::Prepared {
        self.state = prepared.prepared.next.clone();
        prepared.prepared
    }
    fn merge(&mut self) {
        let merged = roster_merge(&self.state, &GROUP).unwrap();
        self.adopt(merged);
    }
}

fn member(pin: &Pin) -> RosterMember {
    RosterMember {
        identity: pin.0.clone(),
        signature_public: pin.1.clone(),
    }
}

fn members(pins: &[Pin]) -> Vec<RosterMember> {
    pins.iter().map(member).collect()
}

fn invite(pin: &Pin, key_package: &[u8]) -> RosterInvite {
    RosterInvite {
        member: member(pin),
        key_package: key_package.to_vec(),
    }
}

impl Peer for Chrono {
    fn name(&self) -> &'static str {
        "chrono-protocol"
    }
    fn pin(&self) -> Pin {
        let (identity, public) = self.state.public_identity();
        (identity.to_vec(), public.to_vec())
    }
    fn key_package(&mut self) -> Vec<u8> {
        let prepared = evaluate(&self.state, Operation::KeyPackage).unwrap();
        self.state = prepared.next;
        prepared.wire.unwrap()
    }
    fn open(&mut self, invited: &[(Pin, Vec<u8>)]) -> (Vec<u8>, Vec<u8>) {
        let invites: Vec<_> = invited.iter().map(|(pin, kp)| invite(pin, kp)).collect();
        let opened = roster_open(&self.state, &GROUP, &invites).unwrap();
        let prepared = self.adopt(opened);
        self.merge();
        (prepared.wire.unwrap(), prepared.welcome.unwrap())
    }
    fn join(&mut self, welcome: &[u8], others: &[Pin]) -> Result<(), String> {
        let joined = roster_join(&self.state, &GROUP, welcome, &members(others))
            .map_err(|e| format!("{e:?}"))?;
        self.adopt(joined);
        Ok(())
    }
    fn add(&mut self, pin: &Pin, key_package: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let added = roster_add(&self.state, &GROUP, &[invite(pin, key_package)]).unwrap();
        let prepared = self.adopt(added);
        self.merge();
        (prepared.wire.unwrap(), prepared.welcome.unwrap())
    }
    fn remove(&mut self, pin: &Pin) -> Vec<u8> {
        let removed = roster_remove(&self.state, &GROUP, &[member(pin)]).unwrap();
        let prepared = self.adopt(removed);
        self.merge();
        prepared.wire.unwrap()
    }
    fn update(&mut self) -> Vec<u8> {
        let updated = roster_update(&self.state, &GROUP).unwrap();
        let prepared = self.adopt(updated);
        self.merge();
        prepared.wire.unwrap()
    }
    fn receive_commit(&mut self, commit: &[u8], others: &[Pin]) -> Result<(), String> {
        let received = roster_receive_control(&self.state, &GROUP, commit, &members(others))
            .map_err(|e| format!("{e:?}"))?;
        self.adopt(received);
        Ok(())
    }
    fn send(&mut self, body: &[u8]) -> Vec<u8> {
        let sent = roster_send(&self.state, &GROUP, body).unwrap();
        self.adopt(sent).wire.unwrap()
    }
    fn receive(&mut self, message: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
        let got = roster_receive(&self.state, &GROUP, message).map_err(|e| format!("{e:?}"))?;
        let sender = got.sender.clone().unwrap();
        Ok((self.adopt(got).plaintext.unwrap(), sender))
    }
    fn export(&mut self, label: &str, context: &[u8], length: usize) -> Vec<u8> {
        export_secret_in_group(&self.state, &GROUP, label, context, length)
            .unwrap()
            .0
    }
    fn epoch(&self) -> u64 {
        export_secret_in_group(&self.state, &GROUP, "Chrono test epoch v1", b"", 16)
            .unwrap()
            .1
    }
}
