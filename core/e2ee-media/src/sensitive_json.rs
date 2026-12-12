/*
 * chrono-protocol
 * sensitive_json.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Size without retaining plaintext, then encode into a non-growing wiped buffer.
use crate::{Error, Result, SensitiveBuffer};
use std::io::{self, Write};
struct Count {
    length: usize,
    limit: usize,
}
impl Write for Count {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.length = self
            .length
            .checked_add(bytes.len())
            .filter(|n| *n <= self.limit)
            .ok_or_else(|| io::Error::other("JSON size limit"))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
struct Exact<'a> {
    bytes: &'a mut Vec<u8>,
    limit: usize,
}
impl Write for Exact<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(io::Error::other("JSON size changed"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub(crate) fn encode<T: serde::Serialize>(value: &T, limit: usize) -> Result<Vec<u8>> {
    let mut count = Count { length: 0, limit };
    serde_json::to_writer(&mut count, value).map_err(|_| Error::Rejected)?;
    let mut output = SensitiveBuffer(Vec::with_capacity(count.length));
    serde_json::to_writer(
        Exact {
            bytes: &mut output.0,
            limit: count.length,
        },
        value,
    )
    .map_err(|_| Error::Rejected)?;
    if output.0.len() != count.length {
        return Err(Error::Rejected);
    }
    Ok(std::mem::take(&mut output.0))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_capacity_matches_escaped_json_and_rejects_over_budget() {
        let value = "public dummy \"\\\n日本語".repeat(4096);
        let expected = serde_json::to_vec(&value).unwrap();
        let actual = encode(&value, expected.len()).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(actual.capacity(), actual.len());
        assert_eq!(encode(&value, expected.len() - 1), Err(Error::Rejected));
    }
    #[test]
    fn serializer_cannot_grow_the_plaintext_allocation_between_passes() {
        struct Changing(std::cell::Cell<bool>);
        impl serde::Serialize for Changing {
            fn serialize<S: serde::Serializer>(
                &self,
                serializer: S,
            ) -> std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(if self.0.replace(true) {
                    "long public dummy"
                } else {
                    "x"
                })
            }
        }
        assert_eq!(
            encode(&Changing(std::cell::Cell::new(false)), 100),
            Err(Error::Rejected)
        );
    }
}
