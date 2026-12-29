//! That the check of a literal in a context refuses what reading it there refuses.

use xsd_rs::{Context, Datatype, SimpleType, error::ErrorKind};

/// Names that are declared or not, lists of them, and literals of other datatypes.
const LITERALS: [&str; 24] = [
    "",
    " ",
    "a",
    "b",
    "p:a",
    "q:a",
    "xml:a",
    "xmlns:a",
    "a b",
    "a a",
    "a  b",
    "p:a p:a",
    "p:a q:a",
    "q:a 1x",
    "p:a q:a a b",
    "1",
    "1 q:a",
    "a:b:c",
    "true",
    "P1D",
    "2002-10-10",
    "2147483648-01-01",
    "2147483648-01-01 q:a",
    "http://example.org/",
];

/// The datatype itself with lists, unions and restrictions of it, as far as it takes part in them.
fn built_from(datatype: Datatype) -> Vec<SimpleType> {
    let names = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
    let mut made = vec![SimpleType::from(datatype)];
    made.extend(SimpleType::list_of(datatype));
    made.extend(SimpleType::union_of([datatype]));
    made.extend(SimpleType::union_of([Datatype::Integer, datatype, Datatype::Date]));
    made.extend(SimpleType::union_of([datatype, Datatype::NcName]));
    made.extend(SimpleType::union_of([datatype, Datatype::Entity, Datatype::QName]));
    let lists = made
        .iter()
        .skip(1)
        .filter_map(|item_type| SimpleType::list_of(item_type).ok())
        .collect::<Vec<_>>();
    made.extend(lists);
    let restricted = made.iter().flat_map(|base| {
        [
            base.restrict().pattern("[^b]*").build(),
            base.restrict().max_length(2).build(),
            base.restrict_in(&names).enumeration(["p:a"]).build(),
            base.restrict_in(&names).enumeration(["a"]).build(),
            base.restrict().assertion("count($value) le 2").build(),
        ]
    });
    let restricted = restricted.filter_map(Result::ok).collect::<Vec<_>>();
    made.extend(restricted);
    made
}

#[test]
fn ctx_2_the_check_in_a_context_refuses_what_reading_in_it_refuses() {
    let declared = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
    let taken_away = Context::partial().namespace("q", "");
    let (mut undeclared, mut read, mut open) = (0, 0, 0);
    for simple_type in Datatype::all().into_iter().flat_map(built_from) {
        for literal in LITERALS {
            for context in [&Context::new(), &declared, &taken_away] {
                let answer = simple_type.validate_in(literal, context);
                match simple_type.parse_in(literal, context) {
                    Ok(_) => {
                        assert_eq!(answer, Ok(()), "{literal:?} as {simple_type} in {context:?}");
                        read += 1;
                    }
                    Err(error) if error.is_violation() => {
                        undeclared += usize::from(error.kind() == ErrorKind::Undeclared);
                        let answer = answer.map_err(|error| error.kind());
                        assert_eq!(answer, Err(error.kind()), "{literal:?} as {simple_type} in {context:?}");
                    }
                    Err(_) => open += 1,
                }
            }
            // The context that knows nothing leaves the form of a name to decide.
            let answer = simple_type.validate_in(literal, &Context::partial());
            assert_eq!(answer, simple_type.validate(literal), "{literal:?} as {simple_type}");
            match simple_type.parse(literal) {
                Ok(_) => assert_eq!(answer, Ok(()), "{literal:?} as {simple_type}"),
                Err(error) if error.is_violation() && error.kind() != ErrorKind::Undeclared => {
                    assert!(answer.is_err_and(|error| error.is_violation()), "{literal:?} as {simple_type}");
                }
                Err(_) => {}
            }
        }
    }
    assert!(
        undeclared > 1_000 && read > 1_000 && open > 1_000,
        "{undeclared} names are not declared, {read} literals have a value, and {open} are left open"
    );
}
