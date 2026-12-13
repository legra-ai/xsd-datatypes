//! Checked selectors, borrowed lexical provenance and exact numeric identities.
use serde::{Deserialize, Serialize};
use xsd_datatypes::{
    NumericInterpretationError as E, NumericLexicalError as L, XsdNumericDatatype as D,
    XsdNumericInterpretation as I, XsdNumericValue as V,
};

#[test]
fn exactly_sixteen_xsd_iris_and_checked_selector_transport() {
    assert_eq!(D::ALL.len(), 16);
    for datatype in D::ALL {
        assert_eq!(D::try_from_iri(datatype.iri()).unwrap(), datatype);
        assert_eq!(
            serde_json::to_string(&datatype).unwrap(),
            format!("\"{}\"", datatype.iri())
        );
        assert_eq!(
            postcard::from_bytes::<D>(&postcard::to_allocvec(&datatype).unwrap()).unwrap(),
            datatype
        );
    }
    for iri in [
        "http://www.w3.org/2002/07/owl#real",
        "http://www.w3.org/2002/07/owl#rational",
        "integer",
        "http://www.w3.org/2001/XMLSchema#Integer",
    ] {
        assert_eq!(D::try_from_iri(iri), Err(L::UnsupportedDatatype));
        assert!(serde_json::from_str::<D>(&format!("\"{iri}\"")).is_err());
    }
}

#[test]
fn borrowed_static_and_owned_interpretation_keep_selector_and_spelling() {
    static TEXT: &str = "+0001";
    let borrowed = D::Integer.borrow_lexical(TEXT).unwrap();
    assert_eq!(borrowed.datatype(), D::Integer);
    assert_eq!(borrowed.lexical().as_ptr(), TEXT.as_ptr());
    assert_eq!(borrowed.value(), &V::try_from_decimal("1", 0).unwrap());
    let owned = {
        let source = String::from("+0001");
        D::Integer.interpret(&source).unwrap()
    };
    assert_eq!(owned.lexical(), TEXT);
    assert_eq!(owned.value(), borrowed.value());
    assert_eq!(
        D::UnsignedByte.interpret("256").unwrap_err(),
        E::Lexical(L::OutOfRange)
    );
    assert_eq!(
        D::Integer.borrow_lexical(" 1 ").unwrap_err(),
        E::Lexical(L::InvalidLexicalForm)
    );
}

#[derive(Serialize, Deserialize)]
struct Envelope<'a> {
    #[serde(borrow)]
    value: I<'a>,
}
#[test]
fn checked_nested_text_and_binary_transport_recompute_values() {
    let wire =
        r#"{"value":{"datatype":"http://www.w3.org/2001/XMLSchema#integer","lexical":"+001"}}"#;
    let decoded: Envelope<'_> = serde_json::from_str(wire).unwrap();
    let pointer = decoded.value.lexical().as_ptr() as usize;
    assert!((wire.as_ptr() as usize..wire.as_ptr() as usize + wire.len()).contains(&pointer));
    assert_eq!(decoded.value.value(), &V::try_from_decimal("1", 0).unwrap());
    let bytes = postcard::to_allocvec(&decoded).unwrap();
    let binary: Envelope<'_> = postcard::from_bytes(&bytes).unwrap();
    let pointer = binary.value.lexical().as_ptr() as usize;
    assert!((bytes.as_ptr() as usize..bytes.as_ptr() as usize + bytes.len()).contains(&pointer));
    assert_eq!(binary.value.lexical(), "+001");
    assert_eq!(binary.value.datatype(), D::Integer);
    let escaped = wire.replace("+001", r"\u0031");
    let decoded: Envelope<'_> = serde_json::from_str(&escaped).unwrap();
    assert_eq!(decoded.value.lexical(), "1");
    assert_eq!(decoded.value.value(), &V::try_from_decimal("1", 0).unwrap());
    for invalid in [
        wire.replace("+001", "1.1"),
        wire.replace("+001", " 1 "),
        wire.replace("integer", "unknown"),
        wire.replace(r#""lexical""#, r#""cached""#),
    ] {
        assert!(serde_json::from_str::<Envelope<'_>>(&invalid).is_err());
    }
}

#[test]
fn interpretation_byte_refusal_is_not_lexical_invalidity() {
    // bounded: one lexical value tests the explicit per-interpretation cap.
    let oversized = "0".repeat(xsd_datatypes::XSD_NUMERIC_INTERPRETATION_MAX_BYTES + 1);
    assert_eq!(
        D::Integer.borrow_lexical(&oversized).unwrap_err(),
        E::InputTooLarge
    );
    assert_eq!(
        D::Integer.interpret(&oversized).unwrap_err(),
        E::InputTooLarge
    );
    assert_eq!(
        D::Integer.interpret("no").unwrap_err(),
        E::Lexical(L::InvalidLexicalForm)
    );
}
