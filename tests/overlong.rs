use utf8_decode::{try_decode_char, Decoder, TryDecoder, Utf8Error};

fn decode_slice(bytes: &[u8]) -> Result<Option<(char, u8)>, Utf8Error> {
    let mut i = 0;
    try_decode_char(bytes, &mut i)
}

#[test]
fn rejects_overlong_two_byte() {
    // C0/C1 encode code points < 0x80, which must use one byte.
    assert!(decode_slice(&[0xC0, 0x80]).is_err());
    assert!(decode_slice(&[0xC1, 0xBF]).is_err());
}

#[test]
fn rejects_overlong_three_byte() {
    // Issue #1 example: E0 80 80 encodes NUL.
    assert!(decode_slice(&[0xE0, 0x80, 0x80]).is_err());
    // E0 9F BF encodes U+07FF, which must use two bytes.
    assert!(decode_slice(&[0xE0, 0x9F, 0xBF]).is_err());
}

#[test]
fn rejects_overlong_four_byte() {
    // F0 80 80 80 encodes NUL.
    assert!(decode_slice(&[0xF0, 0x80, 0x80, 0x80]).is_err());
    // F0 8F BF BF encodes U+FFFF, which must use three bytes.
    assert!(decode_slice(&[0xF0, 0x8F, 0xBF, 0xBF]).is_err());
}

#[test]
fn accepts_shortest_form_boundaries() {
    assert_eq!(decode_slice(&[0xC2, 0x80]), Ok(Some(('\u{80}', 2))));
    assert_eq!(decode_slice(&[0xE0, 0xA0, 0x80]), Ok(Some(('\u{800}', 3))));
    assert_eq!(decode_slice(&[0xF0, 0x90, 0x80, 0x80]), Ok(Some(('\u{10000}', 4))));
    assert_eq!(
        decode_slice(&[0xF4, 0x8F, 0xBF, 0xBF]),
        Ok(Some(('\u{10FFFF}', 4)))
    );
}

#[test]
fn decoder_iterator_rejects_overlong() {
    let mut iter = Decoder::new([0xE0, 0x80, 0x80].into_iter());
    assert!(iter.next().unwrap().is_err());
}

#[test]
fn try_decoder_rejects_overlong() {
    let mut iter = TryDecoder::new([0xC0, 0x80].into_iter().map(Ok::<u8, Utf8Error>));
    assert!(iter.next().unwrap().is_err());
}
