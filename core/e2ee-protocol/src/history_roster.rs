/*
 * chrono-protocol
 * history_roster.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Archive-only conversation metadata. It conveys no current delivery authority.
use crate::InvalidManifest;
use prost::Message;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};
pub const MAX_CONVERSATIONS: u32 = 10_000;
pub const MAX_CONVERSATION_RECORD: usize = 4096;

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[prost(skip_debug)]
#[serde(deny_unknown_fields)]
pub struct HistoryConversation {
    #[prost(uint32, tag = "1")]
    pub version: u32,
    #[prost(string, tag = "2")]
    pub thread_id: String,
    #[prost(string, optional, tag = "3")]
    pub peer_user_id: Option<String>,
    #[prost(string, optional, tag = "4")]
    pub connection_id: Option<String>,
    #[prost(string, tag = "5")]
    pub display_name: String,
    /// Stable public asset reference only, never a signed URL or local path.
    #[prost(string, optional, tag = "6")]
    pub avatar_asset_reference: Option<String>,
    /// 0 unknown,1 family,2 partner,3 friend,4 group. Presentation, not authority.
    #[prost(uint32, tag = "7")]
    pub relationship: u32,
    /// 1 formerly active,2 disconnected,3 deleted,4 unknown archive-only.
    #[prost(uint32, tag = "8")]
    pub archived_status: u32,
    #[prost(sint64, optional, tag = "9")]
    pub created_at_utc_micros: Option<i64>,
}
fn id(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && value.bytes().all(|v| (0x21..=0x7e).contains(&v))
}
impl HistoryConversation {
    pub fn validate(&self) -> Result<(), InvalidManifest> {
        if self.version != 1
            || !id(&self.thread_id, 128)
            || self.peer_user_id.as_deref().is_some_and(|v| !id(v, 128))
            || self.connection_id.as_deref().is_some_and(|v| !id(v, 128))
            || self.display_name.is_empty()
            || self.display_name.len() > 256
            || self.display_name.chars().any(char::is_control)
            || self.relationship > 4
            || !(1..=4).contains(&self.archived_status)
            || self.avatar_asset_reference.as_deref().is_some_and(|v| {
                !id(v, 256)
                    || !v
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_:.".contains(&c))
            })
        {
            return Err(InvalidManifest);
        }
        Ok(())
    }
    pub fn decode_canonical(bytes: &[u8]) -> Result<Self, InvalidManifest> {
        if bytes.len() > MAX_CONVERSATION_RECORD {
            return Err(InvalidManifest);
        }
        let value = Self::decode(bytes).map_err(|_| InvalidManifest)?;
        value.validate()?;
        let canonical = Zeroizing::new(value.encode_to_vec());
        if canonical.as_slice() != bytes {
            return Err(InvalidManifest);
        }
        Ok(value)
    }
}
impl Drop for HistoryConversation {
    fn drop(&mut self) {
        self.thread_id.zeroize();
        self.peer_user_id.zeroize();
        self.connection_id.zeroize();
        self.display_name.zeroize();
        self.avatar_asset_reference.zeroize();
    }
}
