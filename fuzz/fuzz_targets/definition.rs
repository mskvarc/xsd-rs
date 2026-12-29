//! Definitions of several levels made from bytes, and a literal under them.
#![no_main]

#[path = "../../tests/properties/agreement.rs"]
mod agreement;
#[path = "../../tests/properties/any_definition.rs"]
mod any_definition;

use agreement::assert_agreement;
use any_definition::{Definitions, PATTERNS};
use libfuzzer_sys::{arbitrary::Unstructured, fuzz_target};
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    definition::Restriction,
    error::ErrorKind,
    facet::{ExplicitTimezone, WhiteSpace},
};

/// Gives a step one facet, with a text or a number as its value.
type Facet = fn(Restriction<'static>, &str, u64) -> Restriction<'static>;

/// Tests that some values of every datatype pass and others do not.
const ASSERTIONS: [&str; 3] = [
    "count($value) ne 2",
    "string-length(string-join(for $i in $value return string($i), '')) le 4",
    "every $i in $value satisfies string($i) ne '0'",
];

/// The facets that a value or a literal is checked against.
const FACETS: [Facet; 14] = [
    |step, _, number| step.length(number),
    |step, _, number| step.min_length(number),
    |step, _, number| step.max_length(number),
    |step, _, number| step.total_digits(number),
    |step, _, number| step.fraction_digits(number),
    |step, text, _| step.max_inclusive(text),
    |step, text, _| step.max_exclusive(text),
    |step, text, _| step.min_exclusive(text),
    |step, text, _| step.min_inclusive(text),
    |step, text, _| step.enumeration([text]),
    |step, text, _| step.pattern(text),
    |step, _, number| {
        step.explicit_timezone(if number == 0 {
            ExplicitTimezone::Required
        } else {
            ExplicitTimezone::Prohibited
        })
    },
    |step, _, number| {
        step.white_space(match number {
            0 | 1 => WhiteSpace::Preserve,
            2 | 3 => WhiteSpace::Replace,
            _ => WhiteSpace::Collapse,
        })
    },
    |step, _, number| {
        let [first, second, third] = ASSERTIONS;
        step.assertion(match number {
            0 | 1 => first,
            2 | 3 => second,
            _ => third,
        })
    },
];

/// Restricts a built-in datatype by up to eight facets in steps of their own, and asserts that the chain accepts what
/// every facet accepts that stands alone.
fn assert_chain(input: &mut Unstructured<'_>, datatype: Datatype, literals: &[&str]) {
    let (mut chain, mut alone) = (SimpleType::from(datatype), Vec::new());
    for _ in 0..8 {
        let (Ok(facet), Ok(text), Ok(number)) = (input.choose(&FACETS), input.choose(literals), input.int_in_range(0..=5)) else {
            break;
        };
        // A facet that the chain does not take is left out.
        let Ok(next) = facet(chain.restrict(), text, number).build() else { continue };
        let single = facet(datatype.restrict(), text, number).build();
        assert!(single.is_ok(), "{single:?} but {next:?}");
        alone.extend(single);
        chain = next;
    }
    for literal in literals {
        // A literal whose value is beyond a limit gets no answer from some facets.
        let Ok(value) = datatype.parse(literal) else { continue };
        let is_valid = alone.iter().all(|single| single.validate(literal).is_ok());
        let answer = chain.validate(literal).map_err(|error| error.kind());
        assert_eq!(
            answer,
            if is_valid { Ok(()) } else { Err(ErrorKind::Facet) },
            "{literal:?} under {:?}",
            chain.facets()
        );
        if is_valid {
            assert_ne!(chain.contains(&value), Ok(false), "{literal:?} under {:?}", chain.facets());
        }
    }
}

fuzz_target!(|bytes: &[u8]| {
    let mut input = Unstructured::new(bytes);
    let texts = [(); 4].map(|()| input.arbitrary::<&str>().unwrap_or_default());
    let mut literals = texts.to_vec();
    literals.extend([
        "0",
        "-1.50",
        "1e0",
        "NaN",
        "a b",
        " a",
        "a\tb",
        "p:a",
        "0F",
        "P12M",
        "PT24H",
        "2002-10-10",
        "2002-10-10Z",
        "24:00:00",
    ]);
    let mut patterns = texts.to_vec();
    patterns.extend(PATTERNS);

    let datatypes = Datatype::all().map(|datatype| if datatype.is_special() { Datatype::Token } else { datatype });
    if let Ok(datatype) = input.choose(&datatypes) {
        assert_chain(&mut input, *datatype, &literals);
    }
    let mut definitions = Definitions {
        choose: &mut |bound| input.choose_index(bound).unwrap_or_default(),
        literals: &literals,
        patterns: &patterns,
    };
    let simple_type = definitions.datatype(3);
    let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
    let list = texts.join(" ");
    for literal in literals.iter().copied().chain([list.as_str()]) {
        assert_agreement(&simple_type, literal, &context);
        assert_agreement(&simple_type, literal, &Context::partial());
    }
});
