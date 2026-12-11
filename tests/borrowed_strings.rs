//! Borrow-only values retain the exact datatype and caller-owned lexical bytes.
use serde::{Deserialize, Serialize};
use xsd_datatypes::{XsdStringDatatype as D, XsdStringError as E, XsdStringRef};

#[test]
fn checked_borrow_preserves_pointer_selector_and_static_storage() {
    const IRI: &str = D::Token.iri();
    assert!(IRI.ends_with("#token"));
    static TEXT: &str = "alpha beta";
    let value = D::Token.borrow_lexical(TEXT).unwrap();
    assert_eq!(value.datatype(), D::Token);
    assert_eq!(value.lexical().as_ptr(), TEXT.as_ptr());
    assert_eq!(value.value().as_ptr(), TEXT.as_ptr());
    assert_eq!(
        D::Token.borrow_lexical(" a ").unwrap_err(),
        E::InvalidLexical
    );
}

#[derive(Debug, Serialize, Deserialize)]
struct Envelope<'a> {
    #[serde(borrow)]
    value: XsdStringRef<'a>,
}

#[test]
fn borrowed_json_and_binary_decode_check_narrow_selector_and_original_bytes() {
    let wire =
        r#"{"value":{"datatype":"http://www.w3.org/2001/XMLSchema#NCName","lexical":"élève"}}"#;
    let decoded: Envelope<'_> = serde_json::from_str(wire).unwrap();
    let pointer = decoded.value.lexical().as_ptr() as usize;
    assert!((wire.as_ptr() as usize..wire.as_ptr() as usize + wire.len()).contains(&pointer));
    let bytes = postcard::to_allocvec(&decoded).unwrap();
    let binary: Envelope<'_> = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(binary.value.datatype(), D::NcName);
    assert_eq!(binary.value.value(), "élève");
    let pointer = binary.value.lexical().as_ptr() as usize;
    assert!((bytes.as_ptr() as usize..bytes.as_ptr() as usize + bytes.len()).contains(&pointer));
    assert_eq!(serde_json::to_string(&decoded).unwrap(), wire);
    for lexical in ["a:b", "", "with space"] {
        let invalid = wire.replace("élève", lexical);
        assert!(serde_json::from_str::<Envelope<'_>>(&invalid).is_err());
    }
    let escaped = wire.replace("élève", r"a\u0062");
    assert!(serde_json::from_str::<Envelope<'_>>(&escaped).is_err());
}
