/*
 * chrono-protocol
 * sealed_token_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Privacy Pass token tests. The issuer side here is a test
//! key made at run time, never a real key.
use crate::sealed_token::*;
use crate::Error;
use blind_rsa_signatures::{
    BlindSignature, DefaultRng, Deterministic, KeyPairSha384PSSDeterministic, PublicKey,
    PublicKeySha384PSSDeterministic, PublicKeySha384PSSZeroDeterministic, Sha256 as BrsaSha256,
    Signature, PSS,
};
use std::sync::OnceLock;

// RFC 9474 Appendix A.3 (RSABSSA-SHA384-PSS-Deterministic), taken from the RFC text.
// The vector's key is 4096-bit, so it exercises unblind-and-verify, not the 2048-bit rule.
const A3_N: &str = concat!(
    "aec4d69addc70b990ea66a5e70603b6fee27aafebd08f2d94cbe1250c556e047a928d635c3f45ee9b66d1bc628a03bac",
    "9b7c3f416fe20dabea8f3d7b4bbf7f963be335d2328d67e6c13ee4a8f955e05a3283720d3e1f139c38e43e0338ad058a",
    "9495c53377fc35be64d208f89b4aa721bf7f7d3fef837be2a80e0f8adf0bcd1eec5bb040443a2b2792fdca522a7472ae",
    "d74f31a1ebe1eebc1f408660a0543dfe2a850f106a617ec6685573702eaaa21a5640a5dcaf9b74e397fa3af18a2f1b7c",
    "03ba91a6336158de420d63188ee143866ee415735d155b7c2d854d795b7bc236cffd71542df34234221a0413e142d8c6",
    "1355cc44d45bda94204974557ac2704cd8b593f035a5724b1adf442e78c542cd4414fce6f1298182fb6d8e53cef1adfd",
    "2e90e1e4deec52999bdc6c29144e8d52a125232c8c6d75c706ea3cc06841c7bda33568c63a6c03817f722b50fcf89823",
    "7d788a4400869e44d90a3020923dc646388abcc914315215fcd1bae11b1c751fd52443aac8f601087d8d42737c18a3fa",
    "11ecd4131ecae017ae0a14acfc4ef85b83c19fed33cfd1cd629da2c4c09e222b398e18d822f77bb378dea3cb360b605e",
    "5aa58b20edc29d000a66bd177c682a17e7eb12a63ef7c2e4183e0d898f3d6bf567ba8ae84f84f1d23bf8b8e261c3729e",
    "2fa6d07b832e07cddd1d14f55325c6f924267957121902dc19b3b32948bdead5",
);
const A3_E: &str = "010001";
const A3_MSG: &str = "8f3dc6fb8c4a02f4d6352edf0907822c1210a9b32f9bdda4c45a698c80023aa6b59f8cfec5fdbb36331372ebefedae7d";
const A3_INV: &str = concat!(
    "80682c48982407b489d53d1261b19ec8627d02b8cda5336750b8cee332ae260de57b02d72609c1e0e9f28e2040fc65b6",
    "f02d56dbd6aa9af8fde656f70495dfb723ba01173d4707a12fddac628ca29f3e32340bd8f7ddb557cf819f6b01e445ad",
    "96f874ba235584ee71f6581f62d4f43bf03f910f6510deb85e8ef06c7f09d9794a008be7ff2529f0ebb69decef646387",
    "dc767b74939265fec0223aa6d84d2a8a1cc912d5ca25b4e144ab8f6ba054b54910176d5737a2cff011da431bd5f2a0d2",
    "d66b9e70b39f4b050e45c0d9c16f02deda9ddf2d00f3e4b01037d7029cd49c2d46a8e1fc2c0c17520af1f4b5e25ba396",
    "afc4cd60c494a4c426448b35b49635b337cfb08e7c22a39b256dd032c00adddafb51a627f99a0e1704170ac1f1912e49",
    "d9db10ec04c19c58f420212973e0cb329524223a6aa56c7937c5dffdb5d966b6cd4cbc26f3201dd25c80960a1a111b32",
    "947bb78973d269fac7f5186530930ed19f68507540eed9e1bab8b00f00d8ca09b3f099aae46180e04e3584bd7ca054df",
    "18a1504b89d1d1675d0966c4ae1407be325cdf623cf13ff13e4a28b594d59e3eadbadf6136eee7a59d6a444c9eb4e219",
    "8e8a974f27a39eb63af2c9af3870488b8adaad444674f512133ad80b9220e09158521614f1faadfe8505ef57b7df6813",
    "048603f0dd04f4280177a11380fbfc861dbcbd7418d62155248dad5fdec0991f",
);
const A3_BLIND_SIG: &str = concat!(
    "364f6a40dbfbc3bbb257943337eeff791a0f290898a6791283bba581d9eac90a6376a837241f5f73a78a5c6746e1306b",
    "a3adab6067c32ff69115734ce014d354e2f259d4cbfb890244fd451a497fe6ecf9aa90d19a2d441162f7eaa7ce3fc4e8",
    "9fd4e76b7ae585be2a2c0fd6fb246b8ac8d58bcb585634e30c9168a434786fe5e0b74bfe8187b47ac091aa571ffea0a8",
    "64cb906d0e28c77a00e8cd8f6aba4317a8cc7bf32ce566bd1ef80c64de041728abe087bee6cadd0b7062bde5ceef308a",
    "23bd1ccc154fd0c3a26110df6193464fc0d24ee189aea8979d722170ba945fdcce9b1b4b63349980f3a92dc2e5418c54",
    "d38a862916926b3f9ca270a8cf40dfb9772bfbdd9a3e0e0892369c18249211ba857f35963d0e05d8da98f1aa0c6bba58",
    "f47487b8f663e395091275f82941830b050b260e4767ce2fa903e75ff8970c98bfb3a08d6db91ab1746c86420ee2e909",
    "bf681cac173697135983c3594b2def673736220452fde4ddec867d40ff42dd3da36c84e3e52508b891a00f50b4f62d11",
    "2edb3b6b6cc3dbd546ba10f36b03f06c0d82aeec3b25e127af545fac28e1613a0517a6095ad18a98ab79f68801e05c17",
    "5e15bae21f821e80c80ab4fdec6fb34ca315e194502b8f3dcf7892b511aee45060e3994cd15e003861bc7220a2babd7b",
    "40eda03382548a34a7110f9b1779bf3ef6011361611e6bc5c0dc851e1509de1a",
);
const A3_SIG: &str = concat!(
    "6fef8bf9bc182cd8cf7ce45c7dcf0e6f3e518ae48f06f3c670c649ac737a8b8119a34d51641785be151a697ed7825fdf",
    "ece82865123445eab03eb4bb91cecf4d6951738495f8481151b62de869658573df4e50a95c17c31b52e154ae26a04067",
    "d5ecdc1592c287550bb982a5bb9c30fd53a768cee6baabb3d483e9f1e2da954c7f4cf492fe3944d2fe456c1ecaf08403",
    "69e33fb4010e6b44bb1d721840513524d8e9a3519f40d1b81ae34fb7a31ee6b7ed641cb16c2ac999004c2191de020145",
    "7523f5a4700dd649267d9286f5c1d193f1454c9f868a57816bf5ff76c838a2eeb616a3fc9976f65d4371deecfbab2936",
    "2caebdff69c635fe5a2113da4d4d8c24f0b16a0584fa05e80e607c5d9a2f765f1f069f8d4da21f27c2a3b5c984b4ab24",
    "899bef46c6d9323df4862fe51ce300fca40fb539c3bb7fe2dcc9409e425f2d3b95e70e9c49c5feb6ecc9d43442c33d50",
    "003ee936845892fb8be475647da9a080f5bc7f8a716590b3745c2209fe05b17992830ce15f32c7b22cde755c8a2fe50b",
    "d814a0434130b807dc1b7218d4e85342d70695a5d7f29306f25623ad1e8aa08ef71b54b8ee447b5f64e73d09bdd6c3b7",
    "ca224058d7c67cc7551e9241688ada12d859cb7646fbd3ed8b34312f3b49d69802f0eaa11bc4211c2f7a29cd5c01ed01",
    "a39001c5856fab36228f5ee2f2e1110811872fe7c865c42ed59029c706195d52",
);

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

/// DER INTEGER / SEQUENCE helpers, enough to build a PKCS#1 RSAPublicKey from n and e.
fn der_len(len: usize) -> Vec<u8> {
    match len {
        0..=0x7f => vec![len as u8],
        0x80..=0xff => vec![0x81, len as u8],
        _ => vec![0x82, (len >> 8) as u8, len as u8],
    }
}
fn der_integer(bytes: &[u8]) -> Vec<u8> {
    let start = bytes
        .iter()
        .position(|b| *b != 0)
        .unwrap_or(bytes.len() - 1);
    let mut value = bytes[start..].to_vec();
    if value[0] & 0x80 != 0 {
        value.insert(0, 0);
    }
    [vec![0x02], der_len(value.len()), value].concat()
}
fn pkcs1(n: &[u8], e: &[u8]) -> Vec<u8> {
    let body = [der_integer(n), der_integer(e)].concat();
    [vec![0x30], der_len(body.len()), body].concat()
}
fn spki_of(n: &[u8], e: &[u8]) -> Vec<u8> {
    PublicKeySha384PSSDeterministic::from_der(&pkcs1(n, e))
        .unwrap()
        .to_spki()
        .unwrap()
}

/// One 2048-bit test issuer key for the whole module (generation is slow in debug builds).
fn issuer() -> &'static KeyPairSha384PSSDeterministic {
    static KEY: OnceLock<KeyPairSha384PSSDeterministic> = OnceLock::new();
    KEY.get_or_init(|| KeyPairSha384PSSDeterministic::generate(&mut DefaultRng, 2048).unwrap())
}
fn issuer_spki() -> Vec<u8> {
    issuer().pk.to_spki().unwrap()
}
fn sign_all(requests: &[u8], key: &KeyPairSha384PSSDeterministic) -> Vec<u8> {
    requests
        .as_chunks::<TOKEN_REQUEST_SIZE>()
        .0
        .iter()
        .flat_map(|r| key.sk.blind_sign(&r[3..]).unwrap().0)
        .collect()
}
const ISSUER: &[u8] = b"safetap-sealed";

#[test]
fn rfc9474_a3_unblinds_and_verifies() {
    let spki = spki_of(&hex(A3_N), &hex(A3_E));
    let sig = testing::unblind_any(&spki, &hex(A3_BLIND_SIG), &hex(A3_INV), &hex(A3_MSG)).unwrap();
    assert_eq!(sig, hex(A3_SIG));
    // A changed message no longer verifies.
    let mut other = hex(A3_MSG);
    other[0] ^= 1;
    assert_eq!(
        testing::unblind_any(&spki, &hex(A3_BLIND_SIG), &hex(A3_INV), &other).err(),
        Some(Error::CryptoRejected)
    );
    // The 4096-bit vector key is not a 0x0002 issuer key.
    assert_eq!(
        token_request(&[spki], ISSUER, 1).err(),
        Some(Error::InvalidInput)
    );
}

#[test]
fn issued_tokens_have_the_rfc9578_layout_and_verify() {
    let spki = issuer_spki();
    let issuance = token_request(std::slice::from_ref(&spki), ISSUER, 3).unwrap();
    assert_eq!(issuance.requests.len(), 3 * TOKEN_REQUEST_SIZE);
    let key_id = crate::ProfileProvider::default();
    let key_id = {
        use openmls_traits::{crypto::OpenMlsCrypto, types::HashType, OpenMlsProvider};
        key_id.crypto().hash(HashType::Sha2_256, &spki).unwrap()
    };
    for request in issuance.requests.as_chunks::<TOKEN_REQUEST_SIZE>().0.iter() {
        assert_eq!(&request[..2], &[0, 2]);
        assert_eq!(
            request[2], key_id[31],
            "truncated token key id is the last byte"
        );
    }
    let tokens =
        token_finalize(&issuance.pending, &sign_all(&issuance.requests, issuer())).unwrap();
    assert_eq!(tokens.len(), 3 * TOKEN_SIZE);
    let digest = challenge_digest(ISSUER).unwrap();
    let mut nonces = Vec::new();
    for token in tokens.as_chunks::<TOKEN_SIZE>().0.iter() {
        assert_eq!(&token[..2], &[0, 2]);
        assert_eq!(&token[34..66], &digest);
        assert_eq!(&token[66..98], key_id.as_slice());
        nonces.push(token[2..34].to_vec());
        issuer()
            .pk
            .verify(&Signature(token[98..].to_vec()), None, &token[..98])
            .unwrap();
    }
    nonces.sort();
    nonces.dedup();
    assert_eq!(nonces.len(), 3, "each token has its own nonce");
}

#[test]
fn challenge_is_the_rfc9577_encoding_with_empty_context() {
    let digest = challenge_digest(b"ab").unwrap();
    let expected = {
        use openmls_traits::{crypto::OpenMlsCrypto, types::HashType, OpenMlsProvider};
        crate::ProfileProvider::default()
            .crypto()
            .hash(HashType::Sha2_256, &[0, 2, 0, 2, b'a', b'b', 0, 0, 0])
            .unwrap()
    };
    assert_eq!(digest.as_slice(), expected.as_slice());
    assert_eq!(challenge_digest(b"").err(), Some(Error::InvalidInput));
    assert_eq!(challenge_digest(b"a b").err(), Some(Error::InvalidInput));
    assert_eq!(
        challenge_digest(&[b'a'; 256]).err(),
        Some(Error::InvalidInput)
    );
}

#[test]
fn only_canonical_2048_bit_pss_sha384_keys_are_accepted() {
    let spki = issuer_spki();
    let components = issuer().pk.components();
    let (n, e) = (components.n(), components.e());
    // Same modulus under other encodings: salt length 0, SHA-256 parameters, e = 3.
    let pss_zero = PublicKeySha384PSSZeroDeterministic::from_der(&pkcs1(&n, &e))
        .unwrap()
        .to_spki()
        .unwrap();
    let sha256 = PublicKey::<BrsaSha256, PSS, Deterministic>::from_der(&pkcs1(&n, &e))
        .unwrap()
        .to_spki()
        .unwrap();
    let small_e = spki_of(&n, &[3]);
    let big = spki_of(&hex(A3_N), &hex(A3_E));
    for bad in [pss_zero, sha256, small_e, big, Vec::new(), vec![0u8; 900]] {
        assert_eq!(
            token_request(std::slice::from_ref(&bad), ISSUER, 1).err(),
            Some(Error::InvalidInput)
        );
        // A bad second key also refuses the batch.
        assert_eq!(
            token_request(&[spki.clone(), bad], ISSUER, 1).err(),
            Some(Error::InvalidInput)
        );
    }
    // A trailing byte makes the encoding non-canonical.
    let mut trailing = spki.clone();
    trailing.push(0);
    assert_eq!(
        token_request(&[trailing], ISSUER, 1).err(),
        Some(Error::InvalidInput)
    );
    // Key count and batch size bounds.
    assert_eq!(
        token_request(&[], ISSUER, 1).err(),
        Some(Error::InvalidInput)
    );
    assert_eq!(
        token_request(&[spki.clone(), spki.clone(), spki.clone()], ISSUER, 1).err(),
        Some(Error::InvalidInput)
    );
    assert_eq!(
        token_request(std::slice::from_ref(&spki), ISSUER, 0).err(),
        Some(Error::InvalidInput)
    );
    assert_eq!(
        token_request(
            std::slice::from_ref(&spki),
            ISSUER,
            MAX_TOKENS_PER_REQUEST + 1
        )
        .err(),
        Some(Error::InvalidInput)
    );
    assert!(token_request(&[spki.clone(), spki], ISSUER, MAX_TOKENS_PER_REQUEST).is_ok());
}

#[test]
fn finalize_refuses_wrong_responses_and_pending_state() {
    let spki = issuer_spki();
    let issuance = token_request(&[spki], ISSUER, 2).unwrap();
    let responses = sign_all(&issuance.requests, issuer());
    // Wrong count or length.
    assert_eq!(
        token_finalize(&issuance.pending, &responses[..TOKEN_NK]).err(),
        Some(Error::InvalidInput)
    );
    assert_eq!(
        token_finalize(&issuance.pending, &[responses.clone(), vec![0]].concat()).err(),
        Some(Error::InvalidInput)
    );
    // A response from another key does not unblind into a valid signature.
    // A signature from another key: the blinded value may not be below the other modulus, so its top byte is cleared
    // (any value below the modulus stands for "a response not made for this blinding").
    let other = KeyPairSha384PSSDeterministic::generate(&mut DefaultRng, 2048).unwrap();
    let foreign: Vec<u8> = issuance
        .requests
        .as_chunks::<TOKEN_REQUEST_SIZE>()
        .0
        .iter()
        .flat_map(|r| {
            let mut m = r[3..].to_vec();
            m[0] = 0;
            other.sk.blind_sign(&m).unwrap().0
        })
        .collect();
    assert_eq!(
        token_finalize(&issuance.pending, &foreign).err(),
        Some(Error::CryptoRejected)
    );
    // Swapped responses do not verify either (each is bound to its own blinding).
    let swapped = [&responses[TOKEN_NK..], &responses[..TOKEN_NK]].concat();
    assert_eq!(
        token_finalize(&issuance.pending, &swapped).err(),
        Some(Error::CryptoRejected)
    );
    // Tampered pending state.
    let mut bytes = issuance.pending.as_bytes().to_vec();
    bytes[0] ^= 1;
    assert_eq!(
        token_finalize(&TokenPending::from_bytes(bytes), &responses).err(),
        Some(Error::InvalidInput)
    );
    let mut truncated = issuance.pending.as_bytes().to_vec();
    truncated.pop();
    assert_eq!(
        token_finalize(&TokenPending::from_bytes(truncated), &responses).err(),
        Some(Error::InvalidInput)
    );
    // The genuine responses still work.
    assert_eq!(
        token_finalize(&issuance.pending, &responses).unwrap().len(),
        2 * TOKEN_SIZE
    );
    let _ = BlindSignature(Vec::new());
}
