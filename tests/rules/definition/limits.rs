//! The limits that bound the work for a definition.

use crate::definition::{list_of, union_of};
use std::{iter, thread};
use xsd_rs::{
    Datatype,
    SimpleType,
    definition::{DefinitionError, DefinitionErrorKind},
    error::Limit,
};

/// A step from one datatype to the next one.
type Step = fn(&SimpleType) -> Result<SimpleType, DefinitionError>;

/// The ways to go on from a datatype.
const STEPS: [Step; 4] = [
    |base| base.restrict().pattern("[0-9 ]*").build(),
    |base| SimpleType::union_of([base]),
    |base| base.named("http://example.org/", "name")?.restrict().build(),
    |base| {
        // A list can stand in a union, and no list in a list.
        if base.item_type().is_some() || SimpleType::list_of(base).is_err() {
            SimpleType::union_of([base])
        } else {
            SimpleType::list_of(base)
        }
    },
];

/// Asserts that an error names the limit and blames nothing.
fn assert_beyond(error: &DefinitionError, limit: Limit) {
    assert_eq!((error.kind(), error.limit()), (DefinitionErrorKind::Unsupported, Some(limit)));
    assert!(!error.is_violation());
}

/// The deepest datatype that the steps lead to, taken in turn.
fn deepest(steps: &[Step]) -> SimpleType {
    let mut datatype = SimpleType::from(Datatype::Integer);
    for (levels, step) in steps.iter().cycle().enumerate() {
        match step(&datatype) {
            Ok(next) => datatype = next,
            Err(error) => {
                assert!(levels >= 128, "only {levels} steps");
                assert_beyond(&error, Limit::Nesting);
                return datatype;
            }
        }
    }
    datatype
}

#[test]
fn cost_7_a_definition_of_256_levels_fits_a_stack_of_one_mebibyte() {
    let mut datatype = SimpleType::from(Datatype::Integer);
    for _ in 0..256 {
        datatype = datatype.restrict().build().unwrap();
    }
    assert_beyond(&datatype.restrict().build().unwrap_err(), Limit::Nesting);
    // Nothing is read for a step that has no room, so no other fault of it is found.
    assert_beyond(&datatype.restrict().pattern("(").max_inclusive("x").build().unwrap_err(), Limit::Nesting);
    assert_beyond(&SimpleType::list_of(&datatype).unwrap_err(), Limit::Nesting);
    assert_beyond(&SimpleType::union_of([&datatype]).unwrap_err(), Limit::Nesting);
    assert_eq!(datatype.validate("7"), Ok(()));

    let run = || {
        for steps in [&STEPS[..], &STEPS[..1], &STEPS[1..2], &STEPS[..2], &STEPS[1..3], &STEPS[2..]] {
            let datatype = deepest(steps);
            for literal in ["7", "many", ""] {
                let is_valid = datatype.validate(literal).is_ok();
                assert_eq!(datatype.assess(literal).is_ok(), is_valid, "{literal:?}");
                assert_eq!(datatype.canonicalize(literal).is_ok(), is_valid, "{literal:?}");
                assert_eq!(datatype.normalize_white_space(" 7 "), "7");
            }
            let value = datatype.parse_typed("7").unwrap();
            assert_eq!(value.to_string(), "7");
            assert_eq!(datatype.contains(value.value()), Ok(true));
            assert_ne!(format!("{datatype} {datatype:?}"), "");
        }
    };
    thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

#[test]
fn a_union_has_at_most_4096_member_types() {
    let many = |count| SimpleType::union_of(iter::repeat_n(Datatype::Date, count));
    assert_eq!(many(4_096).unwrap().member_types().len(), 4_096);
    assert_beyond(&many(4_097).unwrap_err(), Limit::UnionMembers);
    assert_beyond(&SimpleType::union_of(iter::repeat(Datatype::Date)).unwrap_err(), Limit::UnionMembers);
    // The member types of a union in a union count each time, so doubling ends soon.
    let mut union = union_of([Datatype::Date, Datatype::Time]);
    let mut doublings = 0;
    let error = loop {
        match SimpleType::union_of([&union, &union]) {
            Ok(next) => union = next,
            Err(error) => break error,
        }
        doublings += 1;
    };
    assert_beyond(&error, Limit::UnionMembers);
    // 2, 6, 14 and so on up to 4,094.
    assert_eq!(doublings, 10);
    assert!(union.validate("none").is_err());
    assert_ne!(format!("{union:?}"), "");
    assert_beyond(&SimpleType::union_of([list_of(&union), list_of(&union)]).unwrap_err(), Limit::UnionMembers);
}

#[test]
fn a_member_type_counts_each_time_that_it_is_reached() {
    // Each level names the one below it twice, so a literal would be checked 2^40 times at the top.
    let steps: [Step; 3] = [
        |base| SimpleType::union_of([base, base]),
        |base| SimpleType::union_of([base.restrict().build()?, base.restrict().pattern(".*").build()?]),
        |base| {
            let named = base.named("", "level")?;
            SimpleType::union_of([&named, &named])
        },
    ];
    for step in steps {
        let mut union = union_of([Datatype::Date, Datatype::Time]);
        let error = (0..40).find_map(|_| match step(&union) {
            Ok(next) => {
                union = next;
                None
            }
            Err(error) => Some(error),
        });
        assert_beyond(&error.unwrap(), Limit::UnionMembers);
        // A list has the member types of its items, and so have two lists together.
        let list = list_of(&union);
        assert!(list.validate("none none").is_err());
        assert_beyond(&SimpleType::union_of([&list, &list]).unwrap_err(), Limit::UnionMembers);
        let short = list.restrict().max_length(2).build().unwrap();
        assert_beyond(&SimpleType::union_of([&list, &short]).unwrap_err(), Limit::UnionMembers);
        // The sum is refused before anything looks at the member types one by one.
        assert_beyond(&SimpleType::union_of(iter::repeat_n(&list, 4_096)).unwrap_err(), Limit::UnionMembers);
    }
}
