/*
 * chrono-protocol
 * pairwise.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Head-authority co-signing of the one fixed pairwise registration statement.
//! This is a signature operation; no pairwise secret is imported or exported.
use crate::{Error, Result};
pub use chrono_protocol_ratchet_contract::IdentityStatement;
use openmls_traits::{crypto::OpenMlsCrypto, OpenMlsProvider};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairwiseIdentitySignRequest {
    pub statement: IdentityStatement,
    pub account_signature: Vec<u8>,
    pub now_milliseconds: u64,
}

pub(crate) fn validated_content(
    request: &PairwiseIdentitySignRequest,
    credential: &[u8],
    head_ed: &[u8],
) -> Result<Vec<u8>> {
    request
        .statement
        .validate_at(request.now_milliseconds)
        .map_err(|_| Error::InvalidInput)?;
    if request.statement.credential != credential
        || request.statement.global_head_ed.as_bytes().as_slice() != head_ed
        || request.account_signature.len() != 64
    {
        return Err(Error::InvalidInput);
    }
    let content = request
        .statement
        .canonical_bytes()
        .map_err(|_| Error::InvalidInput)?;
    crate::ProfileProvider::default()
        .crypto()
        .verify_signature(
            crate::SUITE.signature_algorithm(),
            &content,
            request.statement.account_ed.as_bytes(),
            &request.account_signature,
        )
        .map_err(|_| Error::CryptoRejected)?;
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{binding::CredentialBinding, Snapshot};
    use chrono_protocol_ratchet_contract::{PROFILE, PROTOCOL_VERSION};
    use openmls_basic_credential::SignatureKeyPair;
    use openmls_traits::signatures::Signer;
    use zeroize::Zeroizing;

    fn fixture() -> (Snapshot, SignatureKeyPair, PairwiseIdentitySignRequest) {
        let credential = CredentialBinding {
            environment: 1,
            account: [1; 16].into(),
            device: [2; 16].into(),
            identity_epoch: 1,
        }
        .encode()
        .unwrap();
        let head = Snapshot::bootstrap(&credential).unwrap();
        let account = SignatureKeyPair::new(crate::SUITE.signature_algorithm()).unwrap();
        let request = PairwiseIdentitySignRequest {
            statement: IdentityStatement {
                operation_id: [3; 16].into(),
                global_head_id: [4; 16].into(),
                credential,
                global_head_ed: head.public_identity().1.try_into().unwrap(),
                profile: PROFILE.into(),
                minimum_profile: PROFILE.into(),
                capability_revision: 1,
                protocol_version: PROTOCOL_VERSION,
                sub_generation: 1,
                account_ed: account.public().try_into().unwrap(),
                account_curve: [5; 32].into(),
                nonce: [6; 32].into(),
                expires_milliseconds: 1_800_000_300_000,
            },
            account_signature: vec![],
            now_milliseconds: 1_800_000_000_000,
        };
        (head, account, request)
    }
    fn sign_account(account: &SignatureKeyPair, request: &mut PairwiseIdentitySignRequest) {
        request.account_signature = account
            .operation_signer()
            .sign(&request.statement.canonical_bytes().unwrap())
            .unwrap();
    }
    #[test]
    fn authority_signature_verifies_and_snapshot_is_unchanged() {
        let (head, account, mut request) = fixture();
        sign_account(&account, &mut request);
        let before = Zeroizing::new(head.encode_secret().unwrap());
        let sig = head.sign_pairwise_identity(&request).unwrap();
        crate::ProfileProvider::default()
            .crypto()
            .verify_signature(
                crate::SUITE.signature_algorithm(),
                &request.statement.canonical_bytes().unwrap(),
                head.public_identity().1,
                &sig,
            )
            .unwrap();
        assert!(*before == *Zeroizing::new(head.encode_secret().unwrap()));
        assert_eq!(sig.len(), 64);
        let body = serde_json::to_vec(&request).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        value["extra"] = true.into();
        assert!(serde_json::from_value::<PairwiseIdentitySignRequest>(value).is_err());
    }
    #[test]
    fn rejects_other_authority_expiry_and_missing_account_proof() {
        let (head, account, mut request) = fixture();
        assert!(head.sign_pairwise_identity(&request).is_err());
        sign_account(&account, &mut request);
        request.account_signature[0] ^= 1;
        assert!(head.sign_pairwise_identity(&request).is_err());
        sign_account(&account, &mut request);
        request.now_milliseconds = request.statement.expires_milliseconds;
        assert!(head.sign_pairwise_identity(&request).is_err());
        request.now_milliseconds -= 300_000;
        request.statement.credential[9] ^= 1;
        sign_account(&account, &mut request);
        assert!(head.sign_pairwise_identity(&request).is_err());
        let (head, account, mut request) = fixture();
        request.statement.global_head_ed.0[0] ^= 1;
        sign_account(&account, &mut request);
        assert!(head.sign_pairwise_identity(&request).is_err());
    }
}
