/*
 * chrono-protocol
 * secret_bytes.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! The zeroizing byte-array deserializer accepts and rejects exactly what a
//! plain `Vec<u8>` does.
use serde::Deserialize;

#[derive(Deserialize)]
struct One {
    #[serde(deserialize_with = "chrono_protocol_mls::binding::secret_bytes::deserialize")]
    value: Vec<u8>,
}

#[derive(Deserialize)]
struct Maybe {
    #[serde(
        default,
        deserialize_with = "chrono_protocol_mls::binding::secret_bytes::deserialize_option"
    )]
    value: Option<Vec<u8>>,
}

#[test]
fn accepts_the_same_values_as_plain_vec() {
    let long: Vec<u8> = (0..10_000).map(|i| (i % 256) as u8).collect();
    for value in [Vec::new(), vec![0, 255], long] {
        let text = serde_json::to_string(&serde_json::json!({ "value": value })).unwrap();
        assert!(serde_json::from_str::<One>(&text).unwrap().value == value);
        assert!(serde_json::from_str::<Maybe>(&text).unwrap().value == Some(value));
    }
    assert!(serde_json::from_str::<Maybe>(r#"{"value":null}"#)
        .unwrap()
        .value
        .is_none());
    assert!(serde_json::from_str::<Maybe>("{}").unwrap().value.is_none());
}

#[test]
fn rejects_what_plain_vec_rejects() {
    for text in [
        r#"{"value":[256]}"#,
        r#"{"value":[-1]}"#,
        r#"{"value":"abc"}"#,
        r#"{"value":[1.5]}"#,
        r#"{"value":{}}"#,
        r#"{"value":[1,"2"]}"#,
    ] {
        assert!(serde_json::from_str::<One>(text).is_err());
        assert!(serde_json::from_str::<Maybe>(text).is_err());
    }
    assert!(serde_json::from_str::<One>(r#"{"value":null}"#).is_err());
}
