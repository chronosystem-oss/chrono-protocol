/*
 * chrono-protocol
 * pairwise_transition.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Typed current-head consent. This does not authenticate a host's old secret
//! ratchet checkpoint or establish the peer's consent by itself.
use crate::{Error, Result};
pub use chrono_protocol_ratchet_contract::transition::TransitionConfirmation;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairwiseTransitionSignRequest {
    pub confirmation: TransitionConfirmation,
    pub now_milliseconds: u64,
}
pub(crate) fn validated_content(
    request: &PairwiseTransitionSignRequest,
    credential: &[u8],
    head_ed: &[u8],
) -> Result<Vec<u8>> {
    let confirmation = &request.confirmation;
    confirmation
        .plan
        .validate_at(&confirmation.old_roster, request.now_milliseconds)
        .map_err(|_| Error::InvalidInput)?;
    let actor = confirmation
        .plan
        .members
        .iter()
        .find(|m| m.head_id == confirmation.actor_head_id)
        .ok_or(Error::InvalidInput)?;
    if actor.credential != credential || actor.head_ed.as_bytes().as_slice() != head_ed {
        return Err(Error::InvalidInput);
    }
    confirmation
        .canonical_bytes()
        .map_err(|_| Error::InvalidInput)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Snapshot;
    use openmls_traits::{crypto::OpenMlsCrypto, OpenMlsProvider};
    use zeroize::Zeroizing;

    fn fixture() -> (Snapshot, Snapshot, PairwiseTransitionSignRequest) {
        let value: serde_json::Value = serde_json::from_str(include_str!(
            "../../../test-vectors/transition-public-vectors.json"
        ))
        .unwrap();
        let mut confirmation: TransitionConfirmation =
            serde_json::from_value(value["confirmation"].clone()).unwrap();
        let a = Snapshot::bootstrap(&confirmation.plan.members[0].credential).unwrap();
        let b = Snapshot::bootstrap(&confirmation.plan.members[1].credential).unwrap();
        confirmation.plan.members[0].head_ed = a.public_identity().1.try_into().unwrap();
        confirmation.plan.members[1].head_ed = b.public_identity().1.try_into().unwrap();
        (
            a,
            b,
            PairwiseTransitionSignRequest {
                confirmation,
                now_milliseconds: 900_000,
            },
        )
    }
    #[test]
    fn independent_heads_sign_the_same_full_plan_without_export_or_state_change() {
        let (a, b, mut request) = fixture();
        let a_before = Zeroizing::new(a.encode_compact_secret().unwrap());
        let b_before = Zeroizing::new(b.encode_compact_secret().unwrap());
        let digest = request
            .confirmation
            .plan
            .digest(&request.confirmation.old_roster)
            .unwrap();
        for (index, head) in [(0, &a), (1, &b)] {
            request.confirmation.actor_head_id = request.confirmation.plan.members[index].head_id;
            let signature = head.sign_pairwise_transition(&request).unwrap();
            assert_eq!(signature.len(), 64);
            crate::ProfileProvider::default()
                .crypto()
                .verify_signature(
                    crate::SUITE.signature_algorithm(),
                    &request.confirmation.canonical_bytes().unwrap(),
                    head.public_identity().1,
                    &signature,
                )
                .unwrap();
            assert_eq!(
                digest,
                request
                    .confirmation
                    .plan
                    .digest(&request.confirmation.old_roster)
                    .unwrap()
            );
        }
        assert!(*a_before == *Zeroizing::new(a.encode_compact_secret().unwrap()));
        assert!(*b_before == *Zeroizing::new(b.encode_compact_secret().unwrap()));
    }
    #[test]
    fn refuses_other_actor_old_roster_substitution_and_expired_plan() {
        let (a, b, mut request) = fixture();
        assert!(b.sign_pairwise_transition(&request).is_err());
        request.confirmation.plan.old_roster_digest.0[0] ^= 1;
        assert!(a.sign_pairwise_transition(&request).is_err());
        let (a, _, mut request) = fixture();
        request.now_milliseconds = request.confirmation.plan.expires_milliseconds;
        assert!(a.sign_pairwise_transition(&request).is_err());
        request.now_milliseconds = 900_000;
        request.confirmation.plan.creator_head_id = request.confirmation.plan.members[0].head_id;
        assert!(a.sign_pairwise_transition(&request).is_err());
        let (a, _, mut request) = fixture();
        request.confirmation.plan.members[0].head_ed.0[0] ^= 1;
        assert!(a.sign_pairwise_transition(&request).is_err());
        let (a, _, request) = fixture();
        a.sign_pairwise_transition(&request).unwrap();
        let mut unknown = serde_json::to_value(&request).unwrap();
        unknown["digest"] = "caller-selected".into();
        assert!(serde_json::from_value::<PairwiseTransitionSignRequest>(unknown).is_err());
    }
}
