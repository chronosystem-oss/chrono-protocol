/*
 * chrono-protocol
 * operation.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! The request `operation` names. The text is read once, in [`OperationName::parse`];
//! everything after that matches the enum exhaustively, so a new operation cannot be
//! added without saying which fields it takes and which state parts it needs.

/// Operations that read no state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stateless {
    Bootstrap,
    BootstrapBound,
    VerifyKeyPackage,
    VerifyKeyConfirmation,
    SafetyNumber,
    VerifySafetyQr,
    SealedKeyVerify,
    SealedTokenRequest,
    SealedTokenFinalize,
    WireRouting,
    SealEnvelope,
    KeyChangeRoster,
}

/// Operations on the decoded state that do not run an MLS group evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Account {
    StateSplit,
    GroupExportSecret,
    GroupInspect,
    InspectGroups,
    InspectKeyPackages,
    PublicIdentity,
    SignEnrollment,
    SignPairwiseIdentity,
    SignPairwiseTransition,
    RetireGroup,
    SealedKeyRotate,
    OpenEnvelope,
    DiscardKeyPackages,
    DiscardUnopenedGroup,
    SignHistoryBlobGrant,
    SignKeyConfirmation,
    SignActivationOwnership,
    SignActivationFinalize,
    Inspect,
}

/// Multi-member group operations (`roster_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Roster {
    Open,
    Add,
    Join,
    Remove,
    ReceiveControl,
    Update,
    Merge,
    Clear,
    Retire,
    Send,
    Receive,
}

/// Evaluations on the selected group, or on a new group (`open`/`join`, optionally pinned).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Evaluated {
    KeyPackage,
    Open,
    OpenPinned,
    Join,
    JoinPinned,
    Merge,
    Clear,
    Send,
    Receive,
    ReceiveControl,
    SendBound,
    SendBoundAttachments,
    SendBoundControl,
    ReceiveBound,
    Update,
    SelectGroup,
}

/// Evaluations on the group named by the request (`group_*`), not the selected one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InGroup {
    SendBound,
    SendBoundAttachments,
    SendBoundControl,
    ReceiveBound,
    ReceiveControl,
    Update,
    Merge,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationName {
    Stateless(Stateless),
    Account(Account),
    Roster(Roster),
    Evaluated(Evaluated),
    InGroup(InGroup),
}

/// The optional request fields checked by presence, in table order.
#[derive(Clone, Copy)]
pub(crate) enum Field {
    State,
    Identity,
    GroupId,
    PeerIdentity,
    KeyPackage,
    Welcome,
    Body,
    Wire,
    PublicKey,
    Binding,
}

pub(crate) const FIELD_COUNT: usize = 10;

/// Which of the [`Field`]s a request carries (or must carry).
pub(crate) type Presence = [bool; FIELD_COUNT];

fn presence(fields: &[Field]) -> Presence {
    let mut out = [false; FIELD_COUNT];
    for field in fields {
        // Every discriminant is below FIELD_COUNT, so the slot always exists.
        if let Some(slot) = out.get_mut(*field as usize) {
            *slot = true;
        }
    }
    out
}

/// The parts a partitioned state must contain for an operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PartsNeed {
    /// Reads or writes the KeyPackage inventory.
    pub(crate) key_packages: bool,
    /// Reads every group.
    pub(crate) all_groups: bool,
    /// Works on the selected group.
    pub(crate) selected_group: bool,
    /// Never accepts parts (it is the migration into parts).
    pub(crate) refused: bool,
}

impl InGroup {
    /// The same evaluation, run on the named group instead of the selected one.
    pub(crate) const fn evaluated(self) -> Evaluated {
        match self {
            Self::SendBound => Evaluated::SendBound,
            Self::SendBoundAttachments => Evaluated::SendBoundAttachments,
            Self::SendBoundControl => Evaluated::SendBoundControl,
            Self::ReceiveBound => Evaluated::ReceiveBound,
            Self::ReceiveControl => Evaluated::ReceiveControl,
            Self::Update => Evaluated::Update,
            Self::Merge => Evaluated::Merge,
            Self::Clear => Evaluated::Clear,
        }
    }
}

impl Evaluated {
    /// Checks the peer's signature key against the request's pinned key.
    pub(crate) const fn is_pinned(self) -> bool {
        match self {
            Self::OpenPinned | Self::JoinPinned => true,
            Self::KeyPackage
            | Self::Open
            | Self::Join
            | Self::Merge
            | Self::Clear
            | Self::Send
            | Self::Receive
            | Self::ReceiveControl
            | Self::SendBound
            | Self::SendBoundAttachments
            | Self::SendBoundControl
            | Self::ReceiveBound
            | Self::Update
            | Self::SelectGroup => false,
        }
    }
}

impl Roster {
    /// Takes the request's `roster` member list.
    pub(crate) const fn takes_members(self) -> bool {
        match self {
            Self::Open | Self::Join | Self::Add | Self::Remove | Self::ReceiveControl => true,
            Self::Update
            | Self::Merge
            | Self::Clear
            | Self::Retire
            | Self::Send
            | Self::Receive => false,
        }
    }
}

impl OperationName {
    /// Every operation, for tests and documentation.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 66] = {
        use Account as A;
        use Evaluated as E;
        use InGroup as G;
        use Roster as R;
        use Stateless as S;
        [
            Self::Stateless(S::Bootstrap),
            Self::Stateless(S::BootstrapBound),
            Self::Stateless(S::VerifyKeyPackage),
            Self::Stateless(S::VerifyKeyConfirmation),
            Self::Stateless(S::SafetyNumber),
            Self::Stateless(S::VerifySafetyQr),
            Self::Stateless(S::SealedKeyVerify),
            Self::Stateless(S::SealedTokenRequest),
            Self::Stateless(S::SealedTokenFinalize),
            Self::Stateless(S::WireRouting),
            Self::Stateless(S::SealEnvelope),
            Self::Stateless(S::KeyChangeRoster),
            Self::Account(A::StateSplit),
            Self::Account(A::GroupExportSecret),
            Self::Account(A::InspectGroups),
            Self::Account(A::InspectKeyPackages),
            Self::Account(A::PublicIdentity),
            Self::Account(A::SignEnrollment),
            Self::Account(A::SignPairwiseIdentity),
            Self::Account(A::SignPairwiseTransition),
            Self::Account(A::RetireGroup),
            Self::Account(A::SealedKeyRotate),
            Self::Account(A::OpenEnvelope),
            Self::Account(A::DiscardKeyPackages),
            Self::Account(A::DiscardUnopenedGroup),
            Self::Account(A::SignHistoryBlobGrant),
            Self::Account(A::SignKeyConfirmation),
            Self::Account(A::SignActivationOwnership),
            Self::Account(A::SignActivationFinalize),
            Self::Account(A::Inspect),
            Self::Roster(R::Open),
            Self::Roster(R::Add),
            Self::Roster(R::Join),
            Self::Roster(R::Remove),
            Self::Roster(R::ReceiveControl),
            Self::Roster(R::Update),
            Self::Roster(R::Merge),
            Self::Roster(R::Clear),
            Self::Roster(R::Retire),
            Self::Roster(R::Send),
            Self::Roster(R::Receive),
            Self::Evaluated(E::KeyPackage),
            Self::Evaluated(E::Open),
            Self::Evaluated(E::OpenPinned),
            Self::Evaluated(E::Join),
            Self::Evaluated(E::JoinPinned),
            Self::Evaluated(E::Merge),
            Self::Evaluated(E::Clear),
            Self::Evaluated(E::Send),
            Self::Evaluated(E::Receive),
            Self::Evaluated(E::ReceiveControl),
            Self::Evaluated(E::SendBound),
            Self::Evaluated(E::SendBoundAttachments),
            Self::Evaluated(E::SendBoundControl),
            Self::Evaluated(E::ReceiveBound),
            Self::Evaluated(E::Update),
            Self::Evaluated(E::SelectGroup),
            Self::InGroup(G::SendBound),
            Self::InGroup(G::SendBoundAttachments),
            Self::InGroup(G::SendBoundControl),
            Self::InGroup(G::ReceiveBound),
            Self::InGroup(G::ReceiveControl),
            Self::InGroup(G::Update),
            Self::InGroup(G::Merge),
            Self::InGroup(G::Clear),
            // Added after 1.0.0-rc.1, in release order.
            Self::Account(A::GroupInspect),
        ]
    };

    /// The only place request text becomes an operation. Unknown text is `None`.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        use Account as A;
        use Evaluated as E;
        use InGroup as G;
        use Roster as R;
        use Stateless as S;
        Some(match text {
            "bootstrap" => Self::Stateless(S::Bootstrap),
            "bootstrap_bound" => Self::Stateless(S::BootstrapBound),
            "verify_key_package" => Self::Stateless(S::VerifyKeyPackage),
            "verify_key_confirmation" => Self::Stateless(S::VerifyKeyConfirmation),
            "safety_number" => Self::Stateless(S::SafetyNumber),
            "verify_safety_qr" => Self::Stateless(S::VerifySafetyQr),
            "sealed_key_verify" => Self::Stateless(S::SealedKeyVerify),
            "sealed_token_request" => Self::Stateless(S::SealedTokenRequest),
            "sealed_token_finalize" => Self::Stateless(S::SealedTokenFinalize),
            "wire_routing" => Self::Stateless(S::WireRouting),
            "seal_envelope" => Self::Stateless(S::SealEnvelope),
            "key_change_roster" => Self::Stateless(S::KeyChangeRoster),
            "state_split" => Self::Account(A::StateSplit),
            "group_export_secret" => Self::Account(A::GroupExportSecret),
            "group_inspect" => Self::Account(A::GroupInspect),
            "inspect_groups" => Self::Account(A::InspectGroups),
            "inspect_key_packages" => Self::Account(A::InspectKeyPackages),
            "public_identity" => Self::Account(A::PublicIdentity),
            "sign_enrollment" => Self::Account(A::SignEnrollment),
            "sign_pairwise_identity" => Self::Account(A::SignPairwiseIdentity),
            "sign_pairwise_transition" => Self::Account(A::SignPairwiseTransition),
            "retire_group" => Self::Account(A::RetireGroup),
            "sealed_key_rotate" => Self::Account(A::SealedKeyRotate),
            "open_envelope" => Self::Account(A::OpenEnvelope),
            "discard_key_packages" => Self::Account(A::DiscardKeyPackages),
            "discard_unopened_group" => Self::Account(A::DiscardUnopenedGroup),
            "sign_history_blob_grant" => Self::Account(A::SignHistoryBlobGrant),
            "sign_key_confirmation" => Self::Account(A::SignKeyConfirmation),
            "sign_activation_ownership" => Self::Account(A::SignActivationOwnership),
            "sign_activation_finalize" => Self::Account(A::SignActivationFinalize),
            "inspect" => Self::Account(A::Inspect),
            "roster_open" => Self::Roster(R::Open),
            "roster_add" => Self::Roster(R::Add),
            "roster_join" => Self::Roster(R::Join),
            "roster_remove" => Self::Roster(R::Remove),
            "roster_receive_control" => Self::Roster(R::ReceiveControl),
            "roster_update" => Self::Roster(R::Update),
            "roster_merge" => Self::Roster(R::Merge),
            "roster_clear" => Self::Roster(R::Clear),
            "roster_retire" => Self::Roster(R::Retire),
            "roster_send" => Self::Roster(R::Send),
            "roster_receive" => Self::Roster(R::Receive),
            "key_package" => Self::Evaluated(E::KeyPackage),
            "open" => Self::Evaluated(E::Open),
            "open_pinned" => Self::Evaluated(E::OpenPinned),
            "join" => Self::Evaluated(E::Join),
            "join_pinned" => Self::Evaluated(E::JoinPinned),
            "merge" => Self::Evaluated(E::Merge),
            "clear" => Self::Evaluated(E::Clear),
            "send" => Self::Evaluated(E::Send),
            "receive" => Self::Evaluated(E::Receive),
            "receive_control" => Self::Evaluated(E::ReceiveControl),
            "send_bound" => Self::Evaluated(E::SendBound),
            "send_bound_attachments" => Self::Evaluated(E::SendBoundAttachments),
            "send_bound_control" => Self::Evaluated(E::SendBoundControl),
            "receive_bound" => Self::Evaluated(E::ReceiveBound),
            "update" => Self::Evaluated(E::Update),
            "select_group" => Self::Evaluated(E::SelectGroup),
            "group_send_bound" => Self::InGroup(G::SendBound),
            "group_send_bound_attachments" => Self::InGroup(G::SendBoundAttachments),
            "group_send_bound_control" => Self::InGroup(G::SendBoundControl),
            "group_receive_bound" => Self::InGroup(G::ReceiveBound),
            "group_receive_control" => Self::InGroup(G::ReceiveControl),
            "group_update" => Self::InGroup(G::Update),
            "group_merge" => Self::InGroup(G::Merge),
            "group_clear" => Self::InGroup(G::Clear),
            _ => return None,
        })
    }

    /// The request text of this operation (the inverse of [`Self::parse`]).
    #[cfg(test)]
    pub(crate) const fn as_str(self) -> &'static str {
        use Account as A;
        use Evaluated as E;
        use InGroup as G;
        use Roster as R;
        use Stateless as S;
        match self {
            Self::Stateless(S::Bootstrap) => "bootstrap",
            Self::Stateless(S::BootstrapBound) => "bootstrap_bound",
            Self::Stateless(S::VerifyKeyPackage) => "verify_key_package",
            Self::Stateless(S::VerifyKeyConfirmation) => "verify_key_confirmation",
            Self::Stateless(S::SafetyNumber) => "safety_number",
            Self::Stateless(S::VerifySafetyQr) => "verify_safety_qr",
            Self::Stateless(S::SealedKeyVerify) => "sealed_key_verify",
            Self::Stateless(S::SealedTokenRequest) => "sealed_token_request",
            Self::Stateless(S::SealedTokenFinalize) => "sealed_token_finalize",
            Self::Stateless(S::WireRouting) => "wire_routing",
            Self::Stateless(S::SealEnvelope) => "seal_envelope",
            Self::Stateless(S::KeyChangeRoster) => "key_change_roster",
            Self::Account(A::StateSplit) => "state_split",
            Self::Account(A::GroupExportSecret) => "group_export_secret",
            Self::Account(A::GroupInspect) => "group_inspect",
            Self::Account(A::InspectGroups) => "inspect_groups",
            Self::Account(A::InspectKeyPackages) => "inspect_key_packages",
            Self::Account(A::PublicIdentity) => "public_identity",
            Self::Account(A::SignEnrollment) => "sign_enrollment",
            Self::Account(A::SignPairwiseIdentity) => "sign_pairwise_identity",
            Self::Account(A::SignPairwiseTransition) => "sign_pairwise_transition",
            Self::Account(A::RetireGroup) => "retire_group",
            Self::Account(A::SealedKeyRotate) => "sealed_key_rotate",
            Self::Account(A::OpenEnvelope) => "open_envelope",
            Self::Account(A::DiscardKeyPackages) => "discard_key_packages",
            Self::Account(A::DiscardUnopenedGroup) => "discard_unopened_group",
            Self::Account(A::SignHistoryBlobGrant) => "sign_history_blob_grant",
            Self::Account(A::SignKeyConfirmation) => "sign_key_confirmation",
            Self::Account(A::SignActivationOwnership) => "sign_activation_ownership",
            Self::Account(A::SignActivationFinalize) => "sign_activation_finalize",
            Self::Account(A::Inspect) => "inspect",
            Self::Roster(R::Open) => "roster_open",
            Self::Roster(R::Add) => "roster_add",
            Self::Roster(R::Join) => "roster_join",
            Self::Roster(R::Remove) => "roster_remove",
            Self::Roster(R::ReceiveControl) => "roster_receive_control",
            Self::Roster(R::Update) => "roster_update",
            Self::Roster(R::Merge) => "roster_merge",
            Self::Roster(R::Clear) => "roster_clear",
            Self::Roster(R::Retire) => "roster_retire",
            Self::Roster(R::Send) => "roster_send",
            Self::Roster(R::Receive) => "roster_receive",
            Self::Evaluated(E::KeyPackage) => "key_package",
            Self::Evaluated(E::Open) => "open",
            Self::Evaluated(E::OpenPinned) => "open_pinned",
            Self::Evaluated(E::Join) => "join",
            Self::Evaluated(E::JoinPinned) => "join_pinned",
            Self::Evaluated(E::Merge) => "merge",
            Self::Evaluated(E::Clear) => "clear",
            Self::Evaluated(E::Send) => "send",
            Self::Evaluated(E::Receive) => "receive",
            Self::Evaluated(E::ReceiveControl) => "receive_control",
            Self::Evaluated(E::SendBound) => "send_bound",
            Self::Evaluated(E::SendBoundAttachments) => "send_bound_attachments",
            Self::Evaluated(E::SendBoundControl) => "send_bound_control",
            Self::Evaluated(E::ReceiveBound) => "receive_bound",
            Self::Evaluated(E::Update) => "update",
            Self::Evaluated(E::SelectGroup) => "select_group",
            Self::InGroup(G::SendBound) => "group_send_bound",
            Self::InGroup(G::SendBoundAttachments) => "group_send_bound_attachments",
            Self::InGroup(G::SendBoundControl) => "group_send_bound_control",
            Self::InGroup(G::ReceiveBound) => "group_receive_bound",
            Self::InGroup(G::ReceiveControl) => "group_receive_control",
            Self::InGroup(G::Update) => "group_update",
            Self::InGroup(G::Merge) => "group_merge",
            Self::InGroup(G::Clear) => "group_clear",
        }
    }

    /// The request fields this operation takes; every other one must be absent.
    pub(crate) fn fields(self) -> Presence {
        use Account as A;
        use Evaluated as E;
        use Field::{
            Binding, Body, GroupId, Identity, KeyPackage, PeerIdentity, PublicKey, State, Welcome,
            Wire,
        };
        use InGroup as G;
        use Roster as R;
        use Stateless as S;
        presence(match self {
            Self::Stateless(S::Bootstrap | S::BootstrapBound) => &[Identity],
            Self::Stateless(S::VerifyKeyPackage) => &[Identity, KeyPackage, PublicKey],
            Self::Stateless(
                S::VerifyKeyConfirmation
                | S::SafetyNumber
                | S::VerifySafetyQr
                | S::SealedKeyVerify
                | S::SealedTokenRequest
                | S::SealedTokenFinalize
                | S::SealEnvelope
                | S::KeyChangeRoster,
            ) => &[Body],
            Self::Stateless(S::WireRouting) => &[Wire],
            Self::Account(
                A::StateSplit
                | A::InspectGroups
                | A::InspectKeyPackages
                | A::PublicIdentity
                | A::Inspect,
            ) => &[State],
            Self::Account(A::GroupExportSecret | A::GroupInspect) => &[State, GroupId],
            Self::Account(
                A::SignEnrollment
                | A::SignPairwiseIdentity
                | A::SignPairwiseTransition
                | A::RetireGroup
                | A::SealedKeyRotate
                | A::OpenEnvelope
                | A::DiscardKeyPackages
                | A::DiscardUnopenedGroup
                | A::SignHistoryBlobGrant
                | A::SignKeyConfirmation
                | A::SignActivationOwnership
                | A::SignActivationFinalize,
            ) => &[State, Body],
            Self::Roster(
                R::Open | R::Add | R::Remove | R::Update | R::Merge | R::Clear | R::Retire,
            ) => &[State, GroupId],
            Self::Roster(R::Join) => &[State, GroupId, Welcome],
            Self::Roster(R::Send) => &[State, GroupId, Body],
            Self::Roster(R::Receive | R::ReceiveControl) => &[State, GroupId, Wire],
            Self::Evaluated(E::KeyPackage | E::Merge | E::Clear | E::Update) => &[State],
            Self::Evaluated(E::Open) => &[State, GroupId, PeerIdentity, KeyPackage],
            Self::Evaluated(E::OpenPinned) => {
                &[State, GroupId, PeerIdentity, KeyPackage, PublicKey]
            }
            Self::Evaluated(E::Join) => &[State, GroupId, PeerIdentity, Welcome],
            Self::Evaluated(E::JoinPinned) => &[State, GroupId, PeerIdentity, Welcome, PublicKey],
            Self::Evaluated(E::Send) => &[State, Body],
            Self::Evaluated(E::Receive | E::ReceiveControl) => &[State, Wire],
            Self::Evaluated(E::SelectGroup) => &[State, GroupId],
            Self::Evaluated(E::SendBound | E::SendBoundAttachments | E::SendBoundControl) => {
                &[State, Body, Binding]
            }
            Self::Evaluated(E::ReceiveBound) => &[State, Wire, Binding],
            Self::InGroup(G::SendBound | G::SendBoundAttachments | G::SendBoundControl) => {
                &[State, GroupId, Body, Binding]
            }
            Self::InGroup(G::ReceiveBound) => &[State, GroupId, Wire, Binding],
            Self::InGroup(G::ReceiveControl) => &[State, GroupId, Wire],
            Self::InGroup(G::Update | G::Merge | G::Clear) => &[State, GroupId],
        })
    }

    /// Takes the `attachments` list.
    pub(crate) const fn takes_attachments(self) -> bool {
        matches!(
            self,
            Self::Evaluated(Evaluated::SendBoundAttachments | Evaluated::SendBoundControl)
                | Self::InGroup(InGroup::SendBoundAttachments | InGroup::SendBoundControl)
        )
    }

    /// Takes the `control` message.
    pub(crate) const fn takes_control(self) -> bool {
        matches!(
            self,
            Self::Evaluated(Evaluated::SendBoundControl) | Self::InGroup(InGroup::SendBoundControl)
        )
    }

    /// Takes the `export` parameters.
    pub(crate) const fn takes_export(self) -> bool {
        matches!(self, Self::Account(Account::GroupExportSecret))
    }

    /// Takes the `roster` member list.
    pub(crate) const fn takes_roster(self) -> bool {
        match self {
            Self::Roster(operation) => operation.takes_members(),
            Self::Stateless(_) | Self::Account(_) | Self::Evaluated(_) | Self::InGroup(_) => false,
        }
    }

    /// Which parts a partitioned state must hold. Operations on a named group
    /// (`group_*`, `roster_*`) check that group themselves.
    pub(crate) const fn parts_need(self) -> PartsNeed {
        let none = PartsNeed {
            key_packages: false,
            all_groups: false,
            selected_group: false,
            refused: false,
        };
        match self {
            Self::Account(Account::StateSplit) => PartsNeed {
                refused: true,
                ..none
            },
            Self::Account(Account::Inspect) => PartsNeed {
                key_packages: true,
                all_groups: true,
                ..none
            },
            Self::Account(Account::InspectGroups) => PartsNeed {
                all_groups: true,
                ..none
            },
            Self::Account(Account::InspectKeyPackages | Account::DiscardKeyPackages)
            | Self::Roster(Roster::Join)
            | Self::Evaluated(Evaluated::KeyPackage | Evaluated::Join | Evaluated::JoinPinned) => {
                PartsNeed {
                    key_packages: true,
                    ..none
                }
            }
            Self::Evaluated(
                Evaluated::Send
                | Evaluated::Receive
                | Evaluated::ReceiveControl
                | Evaluated::SendBound
                | Evaluated::SendBoundAttachments
                | Evaluated::SendBoundControl
                | Evaluated::ReceiveBound
                | Evaluated::Merge
                | Evaluated::Clear
                | Evaluated::Update,
            ) => PartsNeed {
                selected_group: true,
                ..none
            },
            Self::Stateless(_)
            | Self::Account(
                Account::GroupExportSecret
                | Account::GroupInspect
                | Account::PublicIdentity
                | Account::SignEnrollment
                | Account::SignPairwiseIdentity
                | Account::SignPairwiseTransition
                | Account::RetireGroup
                | Account::SealedKeyRotate
                | Account::OpenEnvelope
                | Account::DiscardUnopenedGroup
                | Account::SignHistoryBlobGrant
                | Account::SignKeyConfirmation
                | Account::SignActivationOwnership
                | Account::SignActivationFinalize,
            )
            | Self::Roster(
                Roster::Open
                | Roster::Add
                | Roster::Remove
                | Roster::ReceiveControl
                | Roster::Update
                | Roster::Merge
                | Roster::Clear
                | Roster::Retire
                | Roster::Send
                | Roster::Receive,
            )
            | Self::Evaluated(Evaluated::Open | Evaluated::OpenPinned | Evaluated::SelectGroup)
            | Self::InGroup(_) => none,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 65 request names of 1.0.0-rc.1. They are part of the ABI and must not change.
    const NAMES: [&str; 65] = [
        "bootstrap",
        "bootstrap_bound",
        "verify_key_package",
        "verify_key_confirmation",
        "safety_number",
        "verify_safety_qr",
        "sealed_key_verify",
        "sealed_token_request",
        "sealed_token_finalize",
        "wire_routing",
        "seal_envelope",
        "key_change_roster",
        "state_split",
        "group_export_secret",
        "inspect_groups",
        "inspect_key_packages",
        "public_identity",
        "sign_enrollment",
        "sign_pairwise_identity",
        "sign_pairwise_transition",
        "retire_group",
        "sealed_key_rotate",
        "open_envelope",
        "discard_key_packages",
        "discard_unopened_group",
        "sign_history_blob_grant",
        "sign_key_confirmation",
        "sign_activation_ownership",
        "sign_activation_finalize",
        "inspect",
        "roster_open",
        "roster_add",
        "roster_join",
        "roster_remove",
        "roster_receive_control",
        "roster_update",
        "roster_merge",
        "roster_clear",
        "roster_retire",
        "roster_send",
        "roster_receive",
        "key_package",
        "open",
        "open_pinned",
        "join",
        "join_pinned",
        "merge",
        "clear",
        "send",
        "receive",
        "receive_control",
        "send_bound",
        "send_bound_attachments",
        "send_bound_control",
        "receive_bound",
        "update",
        "select_group",
        "group_send_bound",
        "group_send_bound_attachments",
        "group_send_bound_control",
        "group_receive_bound",
        "group_receive_control",
        "group_update",
        "group_merge",
        "group_clear",
    ];

    /// Per name, from the 1.0.0-rc.1 string tables: the ten presence fields in `Field`
    /// order, then attachments, control, export, roster, then the parts needed
    /// (KeyPackages, all groups, selected group, refused).
    const RC1_TABLE: [(&str, &str, &str, &str); 65] = [
        ("bootstrap", "0100000000", "0000", "0000"),
        ("bootstrap_bound", "0100000000", "0000", "0000"),
        ("clear", "1000000000", "0000", "0010"),
        ("discard_key_packages", "1000001000", "0000", "1000"),
        ("discard_unopened_group", "1000001000", "0000", "0000"),
        ("group_clear", "1010000000", "0000", "0000"),
        ("group_export_secret", "1010000000", "0010", "0000"),
        ("group_merge", "1010000000", "0000", "0000"),
        ("group_receive_bound", "1010000101", "0000", "0000"),
        ("group_receive_control", "1010000100", "0000", "0000"),
        ("group_send_bound", "1010001001", "0000", "0000"),
        ("group_send_bound_attachments", "1010001001", "1000", "0000"),
        ("group_send_bound_control", "1010001001", "1100", "0000"),
        ("group_update", "1010000000", "0000", "0000"),
        ("inspect", "1000000000", "0000", "1100"),
        ("inspect_groups", "1000000000", "0000", "0100"),
        ("inspect_key_packages", "1000000000", "0000", "1000"),
        ("join", "1011010000", "0000", "1000"),
        ("join_pinned", "1011010010", "0000", "1000"),
        ("key_change_roster", "0000001000", "0000", "0000"),
        ("key_package", "1000000000", "0000", "1000"),
        ("merge", "1000000000", "0000", "0010"),
        ("open", "1011100000", "0000", "0000"),
        ("open_envelope", "1000001000", "0000", "0000"),
        ("open_pinned", "1011100010", "0000", "0000"),
        ("public_identity", "1000000000", "0000", "0000"),
        ("receive", "1000000100", "0000", "0010"),
        ("receive_bound", "1000000101", "0000", "0010"),
        ("receive_control", "1000000100", "0000", "0010"),
        ("retire_group", "1000001000", "0000", "0000"),
        ("roster_add", "1010000000", "0001", "0000"),
        ("roster_clear", "1010000000", "0000", "0000"),
        ("roster_join", "1010010000", "0001", "1000"),
        ("roster_merge", "1010000000", "0000", "0000"),
        ("roster_open", "1010000000", "0001", "0000"),
        ("roster_receive", "1010000100", "0000", "0000"),
        ("roster_receive_control", "1010000100", "0001", "0000"),
        ("roster_remove", "1010000000", "0001", "0000"),
        ("roster_retire", "1010000000", "0000", "0000"),
        ("roster_send", "1010001000", "0000", "0000"),
        ("roster_update", "1010000000", "0000", "0000"),
        ("safety_number", "0000001000", "0000", "0000"),
        ("seal_envelope", "0000001000", "0000", "0000"),
        ("sealed_key_rotate", "1000001000", "0000", "0000"),
        ("sealed_key_verify", "0000001000", "0000", "0000"),
        ("sealed_token_finalize", "0000001000", "0000", "0000"),
        ("sealed_token_request", "0000001000", "0000", "0000"),
        ("select_group", "1010000000", "0000", "0000"),
        ("send", "1000001000", "0000", "0010"),
        ("send_bound", "1000001001", "0000", "0010"),
        ("send_bound_attachments", "1000001001", "1000", "0010"),
        ("send_bound_control", "1000001001", "1100", "0010"),
        ("sign_activation_finalize", "1000001000", "0000", "0000"),
        ("sign_activation_ownership", "1000001000", "0000", "0000"),
        ("sign_enrollment", "1000001000", "0000", "0000"),
        ("sign_history_blob_grant", "1000001000", "0000", "0000"),
        ("sign_key_confirmation", "1000001000", "0000", "0000"),
        ("sign_pairwise_identity", "1000001000", "0000", "0000"),
        ("sign_pairwise_transition", "1000001000", "0000", "0000"),
        ("state_split", "1000000000", "0000", "0001"),
        ("update", "1000000000", "0000", "0010"),
        ("verify_key_confirmation", "0000001000", "0000", "0000"),
        ("verify_key_package", "0100100010", "0000", "0000"),
        ("verify_safety_qr", "0000001000", "0000", "0000"),
        ("wire_routing", "0000000100", "0000", "0000"),
    ];

    /// Operations added since, with the same columns as [`RC1_TABLE`].
    const ADDED_TABLE: [(&str, &str, &str, &str); 1] =
        [("group_inspect", "1010000000", "0000", "0000")];

    fn bits(flags: &[bool]) -> String {
        flags
            .iter()
            .map(|flag| if *flag { '1' } else { '0' })
            .collect()
    }

    #[test]
    fn tables_match_1_0_0_rc_1_and_later_additions() {
        for (name, fields, takes, parts) in RC1_TABLE.into_iter().chain(ADDED_TABLE) {
            let operation = OperationName::parse(name).expect(name);
            assert_eq!(bits(&operation.fields()), fields, "{name} fields");
            let taken = [
                operation.takes_attachments(),
                operation.takes_control(),
                operation.takes_export(),
                operation.takes_roster(),
            ];
            assert_eq!(
                bits(&taken),
                takes,
                "{name} attachments/control/export/roster"
            );
            let need = operation.parts_need();
            let needed = [
                need.key_packages,
                need.all_groups,
                need.selected_group,
                need.refused,
            ];
            assert_eq!(bits(&needed), parts, "{name} parts");
        }
    }

    #[test]
    fn every_name_round_trips() {
        assert_eq!(OperationName::ALL.len(), NAMES.len() + ADDED_TABLE.len());
        let names = NAMES.into_iter().chain(ADDED_TABLE.map(|row| row.0));
        for (operation, name) in OperationName::ALL.into_iter().zip(names) {
            assert_eq!(operation.as_str(), name);
            assert_eq!(OperationName::parse(name), Some(operation));
        }
        for (index, operation) in OperationName::ALL.iter().enumerate() {
            assert!(
                !OperationName::ALL[..index].contains(operation),
                "{operation:?} twice"
            );
        }
    }

    #[test]
    fn near_names_are_unknown() {
        for name in [
            "",
            "Bootstrap",
            "bootstrap ",
            "group_",
            "roster_",
            "group_send",
            "group_receive",
            "group_key_package",
            "group_open",
            "group_select_group",
            "group_export",
            "send_pinned",
            "receive_pinned",
            "roster_inspect",
            "inspect_",
            "_pinned",
            "group_group_update",
        ] {
            assert_eq!(OperationName::parse(name), None, "{name}");
        }
    }

    #[test]
    fn field_order_matches_the_presence_table() {
        assert_eq!(Field::State as usize, 0);
        assert_eq!(Field::Binding as usize + 1, FIELD_COUNT);
        assert_eq!(
            presence(&[Field::Body]),
            [false, false, false, false, false, false, true, false, false, false]
        );
    }

    #[test]
    fn group_operations_evaluate_their_ungrouped_twin() {
        for operation in OperationName::ALL {
            if let OperationName::InGroup(grouped) = operation {
                let twin = OperationName::Evaluated(grouped.evaluated());
                assert_eq!(format!("group_{}", twin.as_str()), operation.as_str());
            }
        }
    }
}
