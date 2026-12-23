/*
 * chrono-protocol
 * limits.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Size limits of request fields, checked before any parsing or cryptography.
//! The values are part of the behaviour since 1.0.0-rc.1; changing one changes what is accepted.

/// A whole JSON request.
pub const MAX_REQUEST: usize = 128 * 1024 * 1024;
/// An encoded state (JSON, compact or a parts container).
pub const MAX_STATE: usize = 32 * 1024 * 1024;
/// An encoded response.
pub(crate) const MAX_RESULT: usize = 160 * 1024 * 1024;
/// MLS wire messages, KeyPackages, Welcomes and plaintext bodies. Only the Commits and
/// Welcomes of roster groups may be larger (`chrono_protocol_mls::roster::MAX_ROSTER_WIRE`).
pub(crate) const MAX_WIRE: usize = 1024 * 1024;

/// A credential identity (own, peer or roster member).
pub(crate) const MAX_IDENTITY: usize = 256;
/// The group ID given when opening or joining a two-member group.
pub(crate) const MAX_NEW_GROUP_ID: usize = 256;
/// The group ID of an existing group (`group_*`, `roster_*`, `select_group`, export).
pub(crate) const MAX_GROUP_ID: usize = 16;
/// A pinned or verified signature public key.
pub(crate) const MAX_PUBLIC_KEY: usize = 32;
/// The signature public key of a roster member (exact length).
pub(crate) const ROSTER_PUBLIC_KEY_LEN: usize = 32;
/// The body of a control message (`send_bound_control`).
pub(crate) const MAX_CONTROL_BODY: usize = 8000;

/// The enrollment content to sign.
pub(crate) const MAX_ENROLLMENT_BODY: usize = 256;
/// Small JSON plans: key confirmation, pairwise identity, retirement, discarding an
/// unopened group, history blob grant, activation and key change roster.
pub(crate) const MAX_PLAN: usize = 4096;
/// The safety number input.
pub(crate) const MAX_SAFETY_NUMBER_INPUT: usize = 8192;
/// Sealed key verification, token request and pairwise transition plans.
pub(crate) const MAX_SEALED_PLAN: usize = 16 * 1024;
/// The pending secret (≤ 4 + 1 + 2 + 800 + 32 + 1 + 20 × 288 bytes) and 20
/// responses of 256 bytes, as JSON byte arrays, stay below this bound.
pub(crate) const MAX_TOKEN_FINALIZE_PLAN: usize = 64 * 1024;
/// A 256 KiB payload as a JSON byte array, plus the 1,216-byte key, stays below this bound.
pub(crate) const MAX_ENVELOPE_PLAN: usize = 2 * 1024 * 1024;
/// The mailbox named by a sealed key rotation.
pub(crate) const MAX_SEALED_KEY_ROTATE_PLAN: usize = 1024;
/// 1,024 KeyPackage references of 32 bytes as JSON stay well below this bound.
pub(crate) const MAX_DISCARD_KEY_PACKAGES_PLAN: usize = 256 * 1024;
