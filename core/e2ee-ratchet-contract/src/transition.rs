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
    CredentialBinding, Error, MAX_CHALLENGE_MILLISECONDS, PROFILE, PROTOCOL_VERSION, Result,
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
    output.extend((value.len() as u16).to_be_bytes());
    output.extend(value.as_bytes());
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub user_id: [u8; 16],
    pub head_id: [u8; 16],
    pub credential: Vec<u8>,
    pub head_ed: [u8; 32],
    pub subidentity_id: [u8; 16],
    pub sub_generation: u64,
    pub capability_revision: u64,
    pub account_ed: [u8; 32],
    pub account_curve: [u8; 32],
}
impl Member {
    pub fn validate(&self) -> Result<()> {
        let credential = CredentialBinding::decode(&self.credential)?;
        if self.user_id != credential.account
            || self.head_id == [0; 16]
            || self.head_ed == [0; 32]
            || self.subidentity_id == [0; 16]
            || self.account_ed == [0; 32]
            || self.account_curve == [0; 32]
            || self.sub_generation != 1
            || self.capability_revision != 1
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    fn append(&self, output: &mut Vec<u8>) {
        output.extend(self.user_id);
        output.extend(self.head_id);
        output.extend(&self.credential);
        output.extend(self.head_ed);
        output.extend(self.subidentity_id);
        output.extend(self.sub_generation.to_be_bytes());
        output.extend(self.capability_revision.to_be_bytes());
        output.extend(self.account_ed);
        output.extend(self.account_curve);
    }
}

fn validate_members(
    members: &[Member; 2],
    creator_head: &[u8; 16],
    creator_sub: &[u8; 16],
) -> Result<()> {
    for member in members {
        member.validate()?;
    }
    let a = CredentialBinding::decode(&members[0].credential)?;
    let b = CredentialBinding::decode(&members[1].credential)?;
    if members[0].user_id >= members[1].user_id
        || a.environment != b.environment
        || a.device == b.device
        || members[0].head_id == members[1].head_id
        || members[0].subidentity_id == members[1].subidentity_id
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
    pub scope_id: [u8; 16],
    pub thread_id: [u8; 16],
    pub generation: u64,
    pub profile: String,
    pub protocol_version: u16,
    pub creator_head_id: [u8; 16],
    pub creator_subidentity_id: [u8; 16],
    pub members: [Member; 2],
}
impl SessionRoster {
    pub fn validate(&self) -> Result<()> {
        validate_members(
            &self.members,
            &self.creator_head_id,
            &self.creator_subidentity_id,
        )?;
        if self.scope_id == [0; 16]
            || self.thread_id == [0; 16]
            || !valid_long(self.generation)
            || self.profile != PROFILE
            || self.protocol_version != PROTOCOL_VERSION
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut out = ROSTER_DOMAIN.to_vec();
        out.extend(self.scope_id);
        out.extend(self.thread_id);
        out.extend(self.generation.to_be_bytes());
        lp(&mut out, &self.profile);
        out.extend(self.protocol_version.to_be_bytes());
        out.extend(self.creator_head_id);
        out.extend(self.creator_subidentity_id);
        append_members(&mut out, &self.members);
        Ok(out)
    }
    pub fn digest(&self) -> Result<[u8; 32]> {
        Ok(Sha256::digest(self.canonical_bytes()?).into())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TransitionPlan {
    pub plan_id: [u8; 16],
    pub thread_id: [u8; 16],
    pub old_protocol: String,
    pub old_profile: String,
    pub old_scope_id: [u8; 16],
    pub old_generation: u64,
    pub old_roster_digest: [u8; 32],
    pub new_intent_id: [u8; 16],
    pub new_generation: u64,
    pub creator_head_id: [u8; 16],
    pub creator_subidentity_id: [u8; 16],
    pub profile: String,
    pub minimum_profile: String,
    pub protocol_version: u16,
    pub reason: u8,
    pub nonce: [u8; 32],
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
        if self.plan_id == [0; 16]
            || self.new_intent_id == [0; 16]
            || self.new_intent_id == old.scope_id
            || self.thread_id != old.thread_id
            || self.old_scope_id != old.scope_id
            || self.old_generation != old.generation
            || self.old_roster_digest != old.digest()?
            || self.old_protocol != PAIRWISE_PROTOCOL
            || self.old_profile != old.profile
            || self.profile != PROFILE
            || self.minimum_profile != PROFILE
            || self.protocol_version != PROTOCOL_VERSION
            || !valid_long(self.new_generation)
            || self.new_generation <= self.old_generation
            || !(1..=3).contains(&self.reason)
            || self.nonce == [0; 32]
            || !valid_long(self.expires_milliseconds)
            || self
                .members
                .iter()
                .map(|m| m.user_id)
                .ne(old.members.iter().map(|m| m.user_id))
        {
            return Err(Error::ScopeMismatch);
        }
        let old_env = CredentialBinding::decode(&old.members[0].credential)?.environment;
        let new_env = CredentialBinding::decode(&self.members[0].credential)?.environment;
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
        out.extend(self.plan_id);
        out.extend(self.thread_id);
        lp(&mut out, &self.old_protocol);
        lp(&mut out, &self.old_profile);
        out.extend(self.old_scope_id);
        out.extend(self.old_generation.to_be_bytes());
        out.extend(self.old_roster_digest);
        out.extend(self.new_intent_id);
        out.extend(self.new_generation.to_be_bytes());
        out.extend(self.creator_head_id);
        out.extend(self.creator_subidentity_id);
        lp(&mut out, &self.profile);
        lp(&mut out, &self.minimum_profile);
        out.extend(self.protocol_version.to_be_bytes());
        out.push(self.reason);
        out.extend(self.nonce);
        out.extend(self.expires_milliseconds.to_be_bytes());
        append_members(&mut out, &self.members);
        Ok(out)
    }
    pub fn digest(&self, old: &SessionRoster) -> Result<[u8; 32]> {
        Ok(Sha256::digest(self.canonical_bytes(old)?).into())
    }
}

/// Full plan/old roster are supplied to the signing boundary. A caller-provided
/// digest is never used in place of structural validation and recomputation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TransitionConfirmation {
    pub operation_id: [u8; 16],
    pub actor_head_id: [u8; 16],
    pub plan: TransitionPlan,
    pub old_roster: SessionRoster,
}
impl TransitionConfirmation {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.plan.validate(&self.old_roster)?;
        if self.operation_id == [0; 16]
            || !self
                .plan
                .members
                .iter()
                .any(|m| m.head_id == self.actor_head_id)
        {
            return Err(Error::ScopeMismatch);
        }
        let mut out = CONFIRMATION_DOMAIN.to_vec();
        out.extend(self.operation_id);
        out.extend(self.actor_head_id);
        out.extend(self.plan.digest(&self.old_roster)?);
        Ok(out)
    }
}
