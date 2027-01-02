#![doc = include_str!("../README.md")]

mod canonical;
mod xml;
pub use xml::{Xml11CharacterError, Xml11Characters, Xml11Name};
mod number;
pub use number::{ExactNumber, ExactNumberError};
mod xsd_boolean;
pub use xsd_boolean::{XSD_BOOLEAN_MAX_BYTES, XsdBooleanError, XsdBooleanValue};
mod xsd_string;
pub use xsd_string::{XSD_STRING_MAX_BYTES, XsdStringDatatype, XsdStringError, XsdStringValue};
mod xsd_any_uri;
pub use xsd_any_uri::{XSD_ANY_URI_MAX_BYTES, XsdAnyUriError, XsdAnyUriValue};
mod xsd_binary;
pub use xsd_binary::{
    XSD_BINARY_MAX_BYTES, XsdBase64BinaryValue, XsdBinaryError, XsdHexBinaryValue,
};
mod xsd_calendar;
pub use xsd_calendar::{
    XSD_CALENDAR_MAX_BYTES, XsdCalendarDatatype, XsdCalendarError, XsdCalendarValue,
};
mod xsd_duration;
pub use xsd_duration::{
    XSD_DURATION_MAX_BYTES, XSD_DURATION_MAX_DIGITS, XsdDurationDatatype, XsdDurationError,
    XsdDurationValue,
};

#[cfg(test)]
mod xsd_any_uri_tests;

#[cfg(test)]
mod xsd_binary_tests;

#[cfg(test)]
mod xsd_binary_transport_tests;

#[cfg(test)]
mod xsd_boolean_tests;

#[cfg(test)]
mod xsd_calendar_tests;

#[cfg(test)]
mod xsd_calendar_transport_tests;

#[cfg(test)]
mod xsd_duration_tests;

#[cfg(test)]
mod xsd_partial_calendar_tests;

#[cfg(test)]
mod xsd_partial_calendar_transport_tests;

#[cfg(test)]
mod xsd_string_tests;

#[cfg(test)]
mod xsd_string_transport_tests;

mod borrowed_string;
pub use borrowed_string::XsdStringRef;

mod numeric;
pub use numeric::{
    NumericInterpretationError, NumericLexicalError, XSD_NUMERIC_INTERPRETATION_MAX_BYTES,
    XsdDecimalCanonicalForm, XsdExactValue, XsdNumericDatatype, XsdNumericInterpretation,
    XsdNumericValue,
};
#[cfg(test)]
mod numeric_requirement_tests;
