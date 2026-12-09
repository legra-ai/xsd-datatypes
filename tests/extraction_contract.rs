//! Cross-family contracts for the extracted implementation.
use xsd_datatypes::{
    ExactNumber, Xml11Characters, Xml11Name, XsdAnyUriValue, XsdBase64BinaryValue, XsdBooleanValue,
    XsdCalendarDatatype, XsdDurationDatatype, XsdHexBinaryValue, XsdStringDatatype,
};

#[test]
fn family_mappings_preserve_lexical_provenance() {
    let boolean = XsdBooleanValue::parse_lexical("1").unwrap();
    assert!(boolean.value());
    assert_eq!(boolean.lexical(), "1");
    assert_eq!(boolean, XsdBooleanValue::parse_lexical("true").unwrap());
    let text = XsdStringDatatype::NcName.parse_lexical("élève").unwrap();
    assert_eq!(text.value(), "élève");
    assert_eq!(
        XsdAnyUriValue::parse_lexical("not an IRI").unwrap().value(),
        "not an IRI"
    );
    assert_eq!(
        XsdHexBinaryValue::parse_lexical("0aFF").unwrap().value(),
        &[10, 255]
    );
    assert_eq!(
        XsdBase64BinaryValue::parse_lexical("Cg==").unwrap().value(),
        &[10]
    );
}

#[test]
fn calendar_and_duration_share_exact_numbers() {
    let calendar = XsdCalendarDatatype::DateTime
        .parse_lexical("2000-02-29T24:00:00Z")
        .unwrap();
    assert_eq!(calendar.lexical(), "2000-02-29T24:00:00Z");
    let duration = XsdDurationDatatype::DayTimeDuration
        .parse_lexical("PT.5S")
        .unwrap();
    assert_eq!(
        duration.seconds(),
        &ExactNumber::try_from_fraction("1", "2").unwrap()
    );
}

#[test]
fn xml_primitives_are_shared_without_rdf_maps_or_iri_parsing() {
    assert!(Xml11Characters::validate("\u{1} text").is_ok());
    let error = Xml11Characters::validate("é\0").unwrap_err();
    assert_eq!(error.byte_offset(), 2);
    assert_eq!(error.character(), '\0');
    assert!(Xml11Name::ncname("élève"));
    assert!(!Xml11Name::ncname("a:b"));
}

#[test]
fn exact_number_queries_do_not_expand_huge_exponents() {
    let huge = ExactNumber::try_from_decimal("1", 1_000_000_000).unwrap();
    assert!(huge.is_integer());
    assert!(huge.is_finite_decimal());
    assert_eq!(huge.range_integer(), None);
    assert_eq!(
        ExactNumber::try_from_integer("128")
            .unwrap()
            .range_integer(),
        Some(128)
    );
    assert!(
        !ExactNumber::try_from_fraction("1", "3")
            .unwrap()
            .is_finite_decimal()
    );
}
