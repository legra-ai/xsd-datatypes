#![doc = include_str!("../README.md")]

mod xml;
pub use xml::{Xml11CharacterError, Xml11Characters, Xml11Name};
mod number;
pub use number::*;
mod xsd_boolean;
pub use xsd_boolean::*;
mod xsd_string;
pub use xsd_string::*;
mod xsd_any_uri;
pub use xsd_any_uri::*;
mod xsd_binary;
pub use xsd_binary::*;
mod xsd_calendar;
pub use xsd_calendar::*;
mod xsd_duration;
pub use xsd_duration::*;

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
