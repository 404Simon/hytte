use aws_lc_rs::aead::{AES_128_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use aws_lc_rs::agreement::{ECDH_P256, PrivateKey, UnparsedPublicKey, agree};
use aws_lc_rs::error::Unspecified;
use aws_lc_rs::hkdf::{HKDF_SHA256, KeyType, Prk, Salt};

const SALT_LEN: usize = 16;
const KEY_LEN: usize = 16;
const RECORD_SIZE: u32 = 4096;
const LAST_RECORD: u8 = 2;

pub struct Recipient {
    pub public_key: Vec<u8>,
    pub secret: Vec<u8>,
}

struct Length(usize);

impl KeyType for Length {
    fn len(&self) -> usize {
        self.0
    }
}

pub fn encrypt(content: &[u8], recipient: &Recipient) -> anyhow::Result<Vec<u8>> {
    let mut salt = [0; SALT_LEN];
    getrandom::fill(&mut salt)?;
    let sender = PrivateKey::generate(&ECDH_P256)?;
    Ok(encrypt_as(&sender, salt, content, recipient)?)
}

fn encrypt_as(
    sender: &PrivateKey,
    salt: [u8; SALT_LEN],
    content: &[u8],
    recipient: &Recipient,
) -> Result<Vec<u8>, Unspecified> {
    let sender_key = sender.compute_public_key()?;
    let sender_key = sender_key.as_ref();
    let receiver_key = UnparsedPublicKey::new(&ECDH_P256, &recipient.public_key);
    let info = [
        b"WebPush: info\0",
        recipient.public_key.as_slice(),
        sender_key,
    ]
    .concat();
    let shared: [u8; 32] = agree(sender, receiver_key, Unspecified, |shared| {
        derive(&extract(&recipient.secret, shared), &info)
    })?;
    let key = extract(&salt, &shared);
    let content_key: [u8; KEY_LEN] = derive(&key, b"Content-Encoding: aes128gcm\0")?;
    let nonce: [u8; NONCE_LEN] = derive(&key, b"Content-Encoding: nonce\0")?;

    let mut sealed = [content, &[LAST_RECORD]].concat();
    LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &content_key)?).seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::empty(),
        &mut sealed,
    )?;
    let sender_key_length = u8::try_from(sender_key.len()).map_err(|_| Unspecified)?;
    Ok([
        salt.as_slice(),
        &RECORD_SIZE.to_be_bytes(),
        &[sender_key_length],
        sender_key,
        &sealed,
    ]
    .concat())
}

fn extract(salt: &[u8], secret: &[u8]) -> Prk {
    Salt::new(HKDF_SHA256, salt).extract(secret)
}

fn derive<const N: usize>(key: &Prk, info: &[u8]) -> Result<[u8; N], Unspecified> {
    let mut derived = [0; N];
    key.expand(&[info], Length(N))?.fill(&mut derived)?;
    Ok(derived)
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    use super::*;

    fn decode(text: &str) -> Vec<u8> {
        URL_SAFE_NO_PAD.decode(text).unwrap()
    }

    #[test]
    fn the_example_of_rfc_8291_is_reproduced() {
        let sender = decode("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw");
        let sender = PrivateKey::from_private_key(&ECDH_P256, &sender).unwrap();
        let salt = decode("DGv6ra1nlYgDCS1FRnbzlw").try_into().unwrap();
        let recipient = Recipient {
            public_key: decode(
                "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
            ),
            secret: decode("BTBZMqHH6r4Tts7J_aSIgg"),
        };
        let content = b"When I grow up, I want to be a watermelon";
        let expected = concat!(
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27ml",
            "mlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPT",
            "pK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN",
        );
        let message = encrypt_as(&sender, salt, content, &recipient).unwrap();
        assert_eq!(message, decode(expected));
    }
}
