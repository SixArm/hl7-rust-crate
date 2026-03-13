#[cfg(feature = "mllp")]
mod tests {
    use hl7::mllp::{decode, encode, CR, EB, SB};

    #[test]
    fn test_encode() {
        let msg = b"MSH|^~\\&|test\r";
        let encoded = encode(msg);
        assert_eq!(encoded[0], SB);
        assert_eq!(&encoded[1..encoded.len() - 2], msg);
        assert_eq!(encoded[encoded.len() - 2], EB);
        assert_eq!(encoded[encoded.len() - 1], CR);
    }

    #[test]
    fn test_decode() {
        let msg = b"MSH|^~\\&|test\r";
        let encoded = encode(msg);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, msg);
    }

    #[test]
    fn test_decode_invalid_no_sb() {
        let data = vec![0x41, EB, CR]; // 'A' instead of SB
        assert!(decode(&data).is_none());
    }

    #[test]
    fn test_decode_invalid_no_eb_cr() {
        let data = vec![SB, 0x41, 0x42]; // No EB+CR ending
        assert!(decode(&data).is_none());
    }

    #[test]
    fn test_decode_too_short() {
        let data = vec![SB, EB];
        assert!(decode(&data).is_none());
    }

    #[test]
    fn test_encode_empty_message() {
        let encoded = encode(b"");
        assert_eq!(encoded, vec![SB, EB, CR]);
    }

    #[test]
    fn test_decode_empty_message() {
        let encoded = vec![SB, EB, CR];
        let decoded = decode(&encoded).unwrap();
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_constants() {
        assert_eq!(SB, 0x0b);
        assert_eq!(EB, 0x1c);
        assert_eq!(CR, 0x0d);
    }

    #[test]
    fn test_roundtrip_encode_decode() {
        let messages = vec![
            b"MSH|^~\\&|A|B|C|D|||||2.4\rPID|1\r".to_vec(),
            b"simple".to_vec(),
            b"".to_vec(),
            b"\x00\x01\x02".to_vec(),
        ];

        for msg in &messages {
            let encoded = encode(msg);
            let decoded = decode(&encoded).unwrap();
            assert_eq!(&decoded, msg);
        }
    }
}
