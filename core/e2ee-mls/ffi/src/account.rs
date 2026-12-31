/*
 * chrono-protocol
 * account.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Operations on the decoded state that do not run an MLS group evaluation:
//! inspection, signatures, sealed keys, discarding and the migration into parts.

use crate::limits::{
    MAX_DISCARD_KEY_PACKAGES_PLAN, MAX_ENROLLMENT_BODY, MAX_ENVELOPE_PLAN, MAX_GROUP_ID, MAX_PLAN,
    MAX_SEALED_KEY_ROTATE_PLAN, MAX_SEALED_PLAN,
};
use crate::operation::Account;
use crate::{encode_state, failure, take, Request, Response};
use chrono_protocol_mls::{binding::CredentialBinding, partition, Error, Snapshot};
use serde::de::DeserializeOwned;

/// Reads the JSON plan in the request body.
fn plan<T: DeserializeOwned>(request: &mut Request, limit: usize) -> Result<T, Error> {
    let bytes = take(&mut request.body, limit, true)?;
    serde_json::from_slice::<T>(&bytes).map_err(|_| Error::InvalidInput)
}

/// `separate`: the state came through the separate (binary sidecar) entry.
pub(crate) fn run(
    operation: Account,
    base: &Snapshot,
    request: &mut Request,
    separate: bool,
) -> Result<Response, Error> {
    use chrono_protocol_mls::{activation, pairwise, pairwise_transition, sealed};
    let mut response = failure(0);
    match operation {
        Account::StateSplit => {
            // Whole state in (JSON or compact), every part out: migration to parts.
            // Separate entry only, like parts themselves (no JSON copy of every secret).
            if !separate {
                return Err(Error::InvalidInput);
            }
            response.state = Some(partition::split_all(base)?);
        }
        Account::GroupExportSecret => {
            let group_id = take(&mut request.group_id, MAX_GROUP_ID, true)?;
            let export = request.export.take().ok_or(Error::InvalidInput)?;
            let (secret, epoch) = chrono_protocol_mls::export_secret_in_group(
                base,
                &group_id,
                &export.label,
                &export.context,
                export.length,
            )?;
            response.secret = Some(secret);
            response.epoch = Some(epoch);
        }
        Account::GroupInspect => {
            let group_id = take(&mut request.group_id, MAX_GROUP_ID, true)?;
            let (revision, group) = base.inspect_group(&group_id)?;
            response.groups = Some(vec![group]);
            response.revision = Some(revision);
        }
        Account::InspectGroups => {
            let (revision, groups) = base.inspect_groups()?;
            response.groups = Some(groups);
            response.revision = Some(revision);
        }
        Account::InspectKeyPackages => {
            let (revision, packages) = base.inspect_key_packages()?;
            response.key_packages = Some(packages);
            response.revision = Some(revision);
        }
        Account::PublicIdentity => {
            let (identity, public_key) = base.public_identity();
            CredentialBinding::decode(identity)?;
            response.identity = Some(identity.to_vec());
            response.public_key = Some(public_key.to_vec());
        }
        Account::SignEnrollment => {
            response.signature =
                Some(base.sign_enrollment(&take(&mut request.body, MAX_ENROLLMENT_BODY, true)?)?);
        }
        Account::SignPairwiseIdentity => {
            let plan = plan::<pairwise::PairwiseIdentitySignRequest>(request, MAX_PLAN)?;
            response.signature = Some(base.sign_pairwise_identity(&plan)?);
        }
        Account::SignPairwiseTransition => {
            let plan = plan::<pairwise_transition::PairwiseTransitionSignRequest>(
                request,
                MAX_SEALED_PLAN,
            )?;
            response.signature = Some(base.sign_pairwise_transition(&plan)?);
        }
        Account::RetireGroup => {
            let plan = plan::<chrono_protocol_mls::GroupRetirementRequest>(request, MAX_PLAN)?;
            response.state = Some(encode_state(&base.retire_group(&plan)?)?);
        }
        Account::SealedKeyRotate => {
            // Mailbox access key: the body names this device's mailbox; the access
            // key comes back in `secret` and is not kept in the state.
            let plan = plan::<sealed::SealedKeyRotateRequest>(request, MAX_SEALED_KEY_ROTATE_PLAN)?;
            let (next, mut publication) = base.rotate_sealed_key(&plan.mailbox_id)?;
            response.state = Some(encode_state(&next)?);
            response.public_key = Some(std::mem::take(&mut publication.public_key));
            response.signature = Some(std::mem::take(&mut publication.signature));
            response.secret = Some(std::mem::take(&mut publication.access_key));
            response.key_version = Some(publication.version);
        }
        Account::OpenEnvelope => {
            let plan = plan::<sealed::OpenRequest>(request, MAX_ENVELOPE_PLAN)?;
            response.plaintext = Some(base.open_envelope(&plan)?.to_vec());
        }
        Account::DiscardKeyPackages => {
            let plan = plan::<chrono_protocol_mls::KeyPackageDiscardRequest>(
                request,
                MAX_DISCARD_KEY_PACKAGES_PLAN,
            )?;
            response.state = Some(encode_state(&base.discard_key_packages(&plan)?)?);
        }
        Account::DiscardUnopenedGroup => {
            let plan = plan::<chrono_protocol_mls::UnopenedGroupDiscardRequest>(request, MAX_PLAN)?;
            response.state = Some(encode_state(&base.discard_unopened_group(&plan)?)?);
        }
        Account::SignHistoryBlobGrant => {
            let plan = plan::<activation::HistoryBlobGrantRequest>(request, MAX_PLAN)?;
            response.signature = Some(base.sign_history_blob_grant(&plan)?);
        }
        Account::SignKeyConfirmation => {
            let plan = plan::<activation::KeyConfirmationRequest>(request, MAX_PLAN)?;
            response.signature = Some(base.sign_key_confirmation(&plan)?);
        }
        Account::SignActivationOwnership => {
            let plan = plan::<activation::OwnershipSignRequest>(request, MAX_PLAN)?;
            response.signature = Some(base.sign_activation_ownership(&plan)?);
        }
        Account::SignActivationFinalize => {
            let plan = plan::<activation::FinalizeSignRequest>(request, MAX_PLAN)?;
            response.signature = Some(base.sign_activation_finalize(&plan)?);
        }
        Account::Inspect => {
            response.epoch = Some(base.epoch()?);
            response.authenticator = Some(base.epoch_authenticator()?);
        }
    }
    Ok(response)
}
