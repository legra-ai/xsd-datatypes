//! Exact mathematical values across decimal, float and double.
use xsd_datatypes::{ExactNumber, XsdExactValue as Exact, XsdNumericDatatype as D};

fn exact(datatype: D, lexical: &str) -> Exact {
    datatype.parse_lexical(lexical).unwrap().to_exact()
}

#[test]
fn one_number_has_one_exact_value_in_every_datatype() {
    let one = Exact::Finite(ExactNumber::try_from_integer("1").unwrap());
    for datatype in D::ALL {
        let lexical = match datatype {
            D::NonPositiveInteger | D::NegativeInteger => "-1",
            _ => "1",
        };
        let is_one = exact(datatype, lexical) == one;
        assert_eq!(is_one, lexical == "1", "{datatype:?}");
    }
    for (decimal, floating) in [("0.5", "5e-1"), ("-1024", "-1.024E3"), ("0", "-0.0")] {
        let decimal = exact(D::Decimal, decimal);
        assert_eq!(exact(D::Float, floating), decimal);
        assert_eq!(exact(D::Double, floating), decimal);
    }
}

#[test]
fn rounded_numbers_keep_the_value_that_they_were_rounded_to() {
    let [decimal, float, double] = [D::Decimal, D::Float, D::Double].map(|d| exact(d, "0.1"));
    assert_ne!(decimal, float);
    assert_ne!(decimal, double);
    assert_ne!(float, double);
    assert_eq!(float, exact(D::Decimal, "0.100000001490116119384765625"));
    // The smallest numbers of both datatypes.
    for (datatype, lexical, power) in [(D::Float, "1e-45", 149), (D::Double, "5e-324", 1074)] {
        let mut expected = 1.0_f64;
        for _ in 0..power {
            expected /= 2.0;
        }
        assert_eq!(exact(datatype, lexical), Exact::from(expected));
    }
}

#[test]
fn values_that_are_not_finite_are_shared_by_float_and_double() {
    for (lexical, expected) in [
        ("INF", Exact::PositiveInfinity),
        ("-INF", Exact::NegativeInfinity),
        ("NaN", Exact::NaN),
    ] {
        assert_eq!(exact(D::Float, lexical), expected);
        assert_eq!(exact(D::Double, lexical), expected);
    }
}

#[test]
fn exact_values_are_transported_in_text_and_binary() {
    for value in [
        exact(D::Double, "0.1"),
        exact(D::Integer, "-7"),
        Exact::NegativeInfinity,
        Exact::PositiveInfinity,
        Exact::NaN,
    ] {
        let text = serde_json::to_string(&value).unwrap();
        assert_eq!(serde_json::from_str::<Exact>(&text).unwrap(), value);
        let bytes = postcard::to_allocvec(&value).unwrap();
        assert_eq!(postcard::from_bytes::<Exact>(&bytes).unwrap(), value);
    }
    assert!(serde_json::from_str::<Exact>("\"infinity\"").is_err());
}
