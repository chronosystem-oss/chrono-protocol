/*
 * chrono-protocol
 * stateless.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Operations that read no state.

use crate::limits::{
    MAX_ENVELOPE_PLAN, MAX_IDENTITY, MAX_PLAN, MAX_PUBLIC_KEY, MAX_SAFETY_NUMBER_INPUT,
    MAX_SEALED_PLAN, MAX_TOKEN_FINALIZE_PLAN, MAX_WIRE,
};
use crate::operation::Stateless;
use crate::{failure, take, Request, Response};
use chrono_protocol_mls::{
    binding::CredentialBinding, verify_key_package_metadata, Error, Snapshot,
};
use zeroize::Zeroizing;

pub(crate) fn run(operation: Stateless, request: &mut Request) -> Result<Response, Error> {
    match operation {
        Stateless::Bootstrap | Stateless::BootstrapBound => {
            let identity = take(&mut request.identity, MAX_IDENTITY, true)?;
            if operation == Stateless::BootstrapBound {
                CredentialBinding::decode(&identity)?;
            }
            let mut response = failure(0);
            response.state = Some(Snapshot::bootstrap(&identity)?.encode_compact_secret()?);
            Ok(response)
        }
        Stateless::VerifyKeyPackage => {
            let verified = verify_key_package_metadata(
                &take(&mut request.key_package, MAX_WIRE, true)?,
                &take(&mut request.identity, MAX_IDENTITY, true)?,
                &take(&mut request.public_key, MAX_PUBLIC_KEY, true)?,
            )?;
            let mut response = failure(0);
            response.key_package_ref = Some(verified.reference);
            response.not_before = Some(verified.not_before);
            response.not_after = Some(verified.not_after);
            Ok(response)
        }
        Stateless::VerifyKeyConfirmation => {
            let bytes = take(&mut request.body, MAX_PLAN, true)?;
            let plan = serde_json::from_slice::<
                chrono_protocol_mls::activation::KeyConfirmationVerification,
            >(&bytes)
            .map_err(|_| Error::InvalidInput)?;
            chrono_protocol_mls::activation::verify_key_confirmation(&plan)?;
            Ok(failure(0))
        }
        Stateless::SafetyNumber | Stateless::VerifySafetyQr => {
            // Safety numbers (src/safety_number.rs).
            let bytes = take(&mut request.body, MAX_SAFETY_NUMBER_INPUT, true)?;
            let input = serde_json::from_slice::<
                chrono_protocol_mls::safety_number::SafetyNumberInput,
            >(&bytes)
            .map_err(|_| Error::InvalidInput)?;
            let computed = chrono_protocol_mls::safety_number::compute_default(&input)?;
            let mut response = failure(0);
            if operation == Stateless::SafetyNumber {
                response.wire = Some(computed.digits);
                response.authenticator = Some(computed.qr.to_vec());
            } else {
                let scanned = input.scanned.as_deref().ok_or(Error::InvalidInput)?;
                let matched =
                    chrono_protocol_mls::safety_number::verify_scanned(&computed, scanned)?;
                response.wire = Some(vec![u8::from(matched)]);
            }
            Ok(response)
        }
        Stateless::SealedKeyVerify => {
            // Sender hiding: envelope keys and envelopes (src/sealed.rs).
            let bytes = take(&mut request.body, MAX_SEALED_PLAN, true)?;
            let plan =
                serde_json::from_slice::<chrono_protocol_mls::sealed::SealedKeyVerification>(
                    &bytes,
                )
                .map_err(|_| Error::InvalidInput)?;
            chrono_protocol_mls::sealed::verify_sealed_key(&plan)?;
            Ok(failure(0))
        }
        Stateless::SealedTokenRequest => {
            // Sender hiding: Privacy Pass tokens (src/sealed_token.rs). The blinding
            // inverses come back in `secret` and must stay on the device until finalize.
            let bytes = Zeroizing::new(take(&mut request.body, MAX_SEALED_PLAN, true)?);
            let plan =
                serde_json::from_slice::<chrono_protocol_mls::sealed_token::TokenRequestPlan>(
                    &bytes,
                )
                .map_err(|_| Error::InvalidInput)?;
            let mut issuance = chrono_protocol_mls::sealed_token::token_request(
                &plan.keys,
                plan.issuer_name.as_bytes(),
                plan.count,
            )?;
            let mut response = failure(0);
            response.wire = Some(std::mem::take(&mut issuance.requests));
            response.secret = Some(issuance.pending.as_bytes().to_vec());
            Ok(response)
        }
        Stateless::SealedTokenFinalize => {
            let bytes = Zeroizing::new(take(&mut request.body, MAX_TOKEN_FINALIZE_PLAN, true)?);
            let mut plan = serde_json::from_slice::<
                chrono_protocol_mls::sealed_token::TokenFinalizePlan,
            >(&bytes)
            .map_err(|_| Error::InvalidInput)?;
            let pending = chrono_protocol_mls::sealed_token::TokenPending::from_bytes(
                std::mem::take(&mut plan.pending),
            );
            let mut response = failure(0);
            response.wire = Some(chrono_protocol_mls::sealed_token::token_finalize(
                &pending,
                &plan.responses,
            )?);
            Ok(response)
        }
        Stateless::WireRouting => {
            // Sender hiding: routing binding of an opened envelope. The binding is an
            // unauthenticated hint that receive_bound then authenticates.
            let bytes = take(&mut request.wire, MAX_WIRE, true)?;
            let mut response = failure(0);
            response.effective_binding = Some(chrono_protocol_mls::sealed::wire_routing(&bytes)?);
            Ok(response)
        }
        Stateless::SealEnvelope => {
            let bytes = take(&mut request.body, MAX_ENVELOPE_PLAN, true)?;
            let plan = serde_json::from_slice::<chrono_protocol_mls::sealed::SealRequest>(&bytes)
                .map_err(|_| Error::InvalidInput)?;
            let mut response = failure(0);
            response.wire = Some(chrono_protocol_mls::sealed::seal_envelope(&plan)?);
            Ok(response)
        }
        Stateless::KeyChangeRoster => {
            let bytes = take(&mut request.body, MAX_PLAN, true)?;
            let plan =
                serde_json::from_slice::<chrono_protocol_mls::activation::KeyChangeRoster>(&bytes)
                    .map_err(|_| Error::InvalidInput)?;
            let mut response = failure(0);
            response.wire = Some(plan.canonical_bytes()?);
            Ok(response)
        }
    }
}
