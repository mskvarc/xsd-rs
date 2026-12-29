//! Definitions beside a plain reading of XSD 1.1 Part 2 section 4.1.4 (Datatype Valid).

use crate::generator::Random;
use std::iter;
use xsd_rs::{
    Context,
    Datatype,
    List,
    SimpleType,
    Value,
    definition::{Assertion, DefinitionError},
    error::ErrorKind,
    facet::Variety,
    text::XmlString,
};

/// The items of a value, each with the active basic member that has it.
type Read = Vec<(Value, Datatype)>;

/// What a facet asks.
enum Test {
    /// Something of the literal.
    Literal(fn(&str) -> bool),
    /// Something of the number of items.
    Length(fn(usize) -> bool),
    /// Something of the items and of the member types that have them, in XPath.
    Assertion(fn(&Read) -> bool),
}

/// A facet in the words of the builder, and as a function of its own.
struct Facet {
    /// The restriction by the facet.
    restrict: fn(&SimpleType) -> Result<SimpleType, DefinitionError>,
    /// What the facet asks.
    test: Test,
}

/// The restriction by an assertion.
fn by_assertion(base: &SimpleType, test: &str) -> Result<SimpleType, DefinitionError> {
    let test = Assertion::new(test).namespace("xs", "http://www.w3.org/2001/XMLSchema");
    base.restrict().assertion(test).build()
}

/// Whether no item is a value of a datatype.
fn none_is(read: &Read, datatype: Datatype) -> bool {
    let is_one = |item_type: Datatype| iter::successors(Some(item_type), |lower| lower.base_type()).any(|base_type| base_type == datatype);
    !read.iter().any(|(_, item_type)| is_one(*item_type))
}

/// Facets that leave some of the literals out.
static FACETS: [Facet; 10] = [
    Facet {
        restrict: |base| base.restrict().pattern(".{0,3}").build(),
        test: Test::Literal(|literal| literal.chars().count() <= 3),
    },
    Facet {
        restrict: |base| base.restrict().pattern("[^0]*").build(),
        test: Test::Literal(|literal| !literal.contains('0')),
    },
    Facet {
        restrict: |base| base.restrict().pattern("[^ ]* .*").build(),
        test: Test::Literal(|literal| literal.contains(' ')),
    },
    Facet {
        restrict: |base| base.restrict().pattern("[a-z ]*").pattern("[^a-z]*").build(),
        test: Test::Literal(|literal| {
            let is_letter = |character: char| character.is_ascii_lowercase();
            !literal.contains(is_letter) || literal.chars().all(|character| is_letter(character) || character == ' ')
        }),
    },
    Facet {
        restrict: |base| base.restrict().min_length(2).build(),
        test: Test::Length(|length| length >= 2),
    },
    Facet {
        restrict: |base| base.restrict().max_length(1).build(),
        test: Test::Length(|length| length <= 1),
    },
    Facet {
        restrict: |base| by_assertion(base, "every $i in $value satisfies not($i instance of xs:integer)"),
        test: Test::Assertion(|read| none_is(read, Datatype::Integer)),
    },
    Facet {
        restrict: |base| by_assertion(base, "every $i in $value satisfies not($i instance of xs:yearMonthDuration)"),
        test: Test::Assertion(|read| none_is(read, Datatype::YearMonthDuration)),
    },
    Facet {
        restrict: |base| by_assertion(base, "every $i in $value satisfies not($i instance of xs:token)"),
        test: Test::Assertion(|read| none_is(read, Datatype::Token)),
    },
    Facet {
        restrict: |base| by_assertion(base, "count($value) ne 1"),
        test: Test::Assertion(|read| read.len() != 1),
    },
];

/// A datatype of the crate, with its parts as the plain reading sees them.
struct Made {
    /// The datatype of the crate.
    simple_type: SimpleType,
    /// What its values are made of.
    structure: Structure,
    /// The facets of every derivation step.
    facets: Vec<&'static Facet>,
}

/// What the values of a datatype are made of.
enum Structure {
    /// Those of a built-in datatype.
    BuiltIn(Datatype),
    /// Lists of values of the item type.
    List(Box<Made>),
    /// Values of the member types.
    Union(Vec<Made>),
}

impl Made {
    /// The built-in datatype.
    fn built_in(datatype: Datatype) -> Made {
        Made {
            simple_type: datatype.into(),
            structure: Structure::BuiltIn(datatype),
            facets: Vec::new(),
        }
    }

    /// The list of these items.
    fn list_of(item_type: Made) -> Made {
        Made {
            simple_type: SimpleType::list_of(&item_type.simple_type).unwrap(),
            structure: Structure::List(Box::new(item_type)),
            facets: Vec::new(),
        }
    }

    /// The union of these member types.
    fn union_of(member_types: Vec<Made>) -> Made {
        Made {
            simple_type: SimpleType::union_of(member_types.iter().map(|member_type| &member_type.simple_type)).unwrap(),
            structure: Structure::Union(member_types),
            facets: Vec::new(),
        }
    }

    /// The restriction by a facet, or the datatype itself where the facet does not apply.
    fn restricted(mut self, facet: &'static Facet) -> Made {
        let applies = match facet.test {
            Test::Literal(_) | Test::Assertion(_) => true,
            Test::Length(_) => self.simple_type.variety() == Some(Variety::List),
        };
        if applies {
            self.simple_type = (facet.restrict)(&self.simple_type).unwrap();
            self.facets.push(facet);
        }
        self
    }

    /// A datatype of up to `depth` levels. One that is an item type is no list and has none among its member types.
    fn random(random: &mut Random, depth: usize, is_item: bool) -> Made {
        let made = match (depth, random.below(4)) {
            (0, _) | (_, 0) => {
                let datatypes = if is_item { &DATATYPES[1..] } else { &DATATYPES[..] };
                Made::built_in(datatypes[random.below(datatypes.len())])
            }
            (_, 1) if !is_item => Made::list_of(Made::random(random, depth - 1, true)),
            (_, _) => Made::union_of((0..=random.below(3)).map(|_| Made::random(random, depth - 1, is_item)).collect()),
        };
        if random.below(2) == 0 {
            made.restricted(&FACETS[random.below(FACETS.len())])
        } else {
            made
        }
    }

    /// Whether every facet accepts a literal and its value, as far as that is known. The items can be counted without it.
    fn accepts(&self, literal: &str, value: Option<&Read>) -> bool {
        self.facets.iter().all(|facet| match facet.test {
            Test::Literal(accepts) => accepts(literal),
            Test::Length(accepts) => accepts(value.map_or_else(|| literal.split(' ').count(), Vec::len)),
            Test::Assertion(accepts) => value.is_none_or(accepts),
        })
    }

    /// Whether a facet of the datatype or of one of its parts is of a kind.
    fn has_facet(&self, is_searched: fn(&Test) -> bool) -> bool {
        let has_facet = self.facets.iter().any(|facet| is_searched(&facet.test));
        has_facet
            || match &self.structure {
                Structure::BuiltIn(_) => false,
                Structure::List(item_type) => item_type.has_facet(is_searched),
                Structure::Union(member_types) => member_types.iter().any(|member_type| member_type.has_facet(is_searched)),
            }
    }

    /// The value of a literal, or the kind of the error.
    fn read(&self, literal: &str, context: &Context<'_>) -> Result<Read, ErrorKind> {
        let read = self.read_structure(literal, context);
        if read.as_ref().err().is_some_and(|kind| !is_open(*kind)) || self.accepts(literal, read.as_ref().ok()) {
            read
        } else {
            Err(ErrorKind::Facet)
        }
    }

    /// The same without the facets of the datatype itself.
    fn read_structure(&self, literal: &str, context: &Context<'_>) -> Result<Read, ErrorKind> {
        match &self.structure {
            Structure::BuiltIn(datatype) => {
                let value = datatype.parse_in(literal, context).map_err(|error| error.kind())?;
                let item_type = datatype.item_type().unwrap_or(*datatype);
                Ok(value.items().iter().map(|item| (item.clone(), item_type)).collect())
            }
            Structure::List(_) if literal.is_empty() => Ok(Vec::new()),
            Structure::List(item_type) => {
                let (mut items, mut open) = (Vec::new(), None);
                for part in literal.split(' ') {
                    // No space stands at an end or beside another one.
                    if part.is_empty() {
                        return Err(ErrorKind::Lexical);
                    }
                    match item_type.read(part, context) {
                        Ok(item) => items.extend(item),
                        Err(kind) if is_open(kind) => {
                            open.get_or_insert(kind);
                        }
                        Err(kind) => return Err(kind),
                    }
                }
                open.map_or(Ok(items), Err)
            }
            Structure::Union(member_types) => {
                let mut refusal = ErrorKind::Lexical;
                for member_type in member_types {
                    match member_type.read(literal, context) {
                        Err(ErrorKind::Undeclared) => refusal = ErrorKind::Undeclared,
                        Err(ErrorKind::Lexical | ErrorKind::Facet) => {}
                        answer => return answer,
                    }
                }
                Err(refusal)
            }
        }
    }

    /// Whether a name that is not declared refuses a literal, also where a limit keeps the value of another item open.
    fn misses_a_declaration(&self, literal: &str, context: &Context<'_>) -> bool {
        match (self.read(literal, context), &self.structure) {
            (Err(ErrorKind::Undeclared), _) => true,
            (Ok(_) | Err(ErrorKind::Lexical | ErrorKind::Facet), _) | (Err(_), Structure::BuiltIn(_)) => false,
            (Err(_), Structure::List(item_type)) => literal.split(' ').any(|part| item_type.misses_a_declaration(part, context)),
            // One member type is open here, and each one that has not refused the literal otherwise has to miss a name.
            (Err(_), Structure::Union(member_types)) => member_types
                .iter()
                .filter(|member_type| !matches!(member_type.read(literal, context), Err(ErrorKind::Lexical | ErrorKind::Facet)))
                .all(|member_type| member_type.misses_a_declaration(literal, context)),
        }
    }

    /// Whether the datatype itself has an assertion.
    fn has_assertion(&self) -> bool {
        self.facets.iter().any(|facet| matches!(facet.test, Test::Assertion(_)))
    }

    /// Whether the datatype holds a list of a union that an assertion on the list, or around it, is asked about. Where that
    /// assertion refuses one member type of an item, the crate does not try the others.
    fn has_asserted_list(&self, is_asserted_around: bool) -> bool {
        let is_asserted = is_asserted_around || self.has_assertion();
        match &self.structure {
            Structure::BuiltIn(_) => false,
            Structure::List(item_type) => is_asserted && matches!(item_type.structure, Structure::Union(_)),
            Structure::Union(member_types) => member_types.iter().any(|member_type| member_type.has_asserted_list(is_asserted)),
        }
    }

    /// Whether a text is in the value space, or the kind of the error where a member type cannot tell. It is its own only
    /// literal.
    fn has_text(&self, text: &str, context: &Context<'_>) -> Result<bool, ErrorKind> {
        let ways = self.ways_of_text(text, context, Around::Nothing);
        match ways.iter().find_map(|way| way.open) {
            Some(kind) if ways.iter().all(|way| way.open.is_some()) => Err(kind),
            Some(_) | None => Ok(!ways.is_empty()),
        }
    }

    /// The ways by which a text is in the value space, each of which gives it one member type.
    ///
    /// An assertion on a union, or around an item, sees the member type that reads the text first (section 4.3.13.3). Where that
    /// one reads another value, every member type counts that has the text.
    fn ways_of_text(&self, text: &str, context: &Context<'_>, around: Around) -> Vec<Way> {
        let is_union = matches!(self.structure, Structure::Union(_));
        let is_asserted = self.has_assertion() || around == Around::AssertedItem;
        let inner = if self.has_assertion() { Around::Assertion } else { around };
        let read = (is_union && is_asserted && self.accepts(text, None)).then(|| self.read_structure(text, context));
        let mut ways = match read {
            Some(Ok(read)) if matches!(read.as_slice(), [(item, _)] if value_of(text).items() == [item.clone()]) => vec![Way { read, open: None }],
            Some(Err(kind)) if is_open(kind) => {
                let mut ways = self.each_way_of_text(text, context, inner);
                for way in &mut ways {
                    way.open = way.open.or(Some(kind));
                }
                ways
            }
            Some(Ok(_) | Err(_)) | None => self.each_way_of_text(text, context, inner),
        };
        ways.retain(|way| self.accepts(text, Some(&way.read)));
        ways
    }

    /// The same for every member type, without the facets of the datatype itself.
    fn each_way_of_text(&self, text: &str, context: &Context<'_>, around: Around) -> Vec<Way> {
        let value = value_of(text);
        match &self.structure {
            Structure::BuiltIn(datatype) if datatype.contains_in(&value, context).unwrap() => {
                let item_type = datatype.item_type().unwrap_or(*datatype);
                let read = value.items().iter().map(|item| (item.clone(), item_type)).collect();
                vec![Way { read, open: None }]
            }
            Structure::List(item_type) if !text.is_empty() && !text.contains(' ') => {
                let around = if around == Around::Nothing { around } else { Around::AssertedItem };
                item_type.ways_of_text(text, context, around)
            }
            Structure::Union(member_types) => {
                let around = if around == Around::AssertedItem { Around::Assertion } else { around };
                let ways = member_types.iter().map(|member_type| member_type.ways_of_text(text, context, around));
                ways.flatten().collect()
            }
            Structure::BuiltIn(_) | Structure::List(_) => Vec::new(),
        }
    }
}

/// What is around a datatype that is asked about a text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Around {
    /// No assertion.
    Nothing,
    /// A union or a list with an assertion.
    Assertion,
    /// The same, and the datatype is the item type of a list.
    AssertedItem,
}

/// A way by which a text is in the value space.
struct Way {
    /// The text with the member type that has it.
    read: Read,
    /// Why nobody can tell whether an assertion sees this member type.
    open: Option<ErrorKind>,
}

/// Whether only the context or a limit stands against a literal, so that a facet can still refuse it for certain.
fn is_open(kind: ErrorKind) -> bool {
    !matches!(kind, ErrorKind::Lexical | ErrorKind::Facet)
}

/// The value that is this text.
fn value_of(text: &str) -> Value {
    XmlString::try_from(text).unwrap().into()
}

/// Datatypes whose lexical spaces overlap. The first one is a list.
const DATATYPES: [Datatype; 18] = [
    Datatype::NmTokens,
    Datatype::String,
    Datatype::Token,
    Datatype::NcName,
    Datatype::Entity,
    Datatype::Boolean,
    Datatype::Integer,
    Datatype::Decimal,
    Datatype::Byte,
    Datatype::Double,
    Datatype::Duration,
    Datatype::YearMonthDuration,
    Datatype::DayTimeDuration,
    Datatype::HexBinary,
    Datatype::Date,
    Datatype::GYear,
    Datatype::QName,
    Datatype::AnyUri,
];

/// Literals of several datatypes each. The last two have values beyond a limit.
const PARTS: [&str; 24] = [
    "",
    "0",
    "1",
    "01",
    "-0",
    "1.0",
    "1.50",
    "1e0",
    "true",
    "NaN",
    "0f",
    "0F",
    "P0M",
    "PT0S",
    "P12M",
    "a",
    "b",
    "p:a",
    "q:a",
    "zz",
    "2002",
    "2002-10-10Z",
    "2147483648-01-01",
    "P18446744073709551616M",
];

#[test]
fn a_definition_accepts_and_reads_what_section_4_1_4_says() {
    let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a").unparsed_entity("b");
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let (mut accepted, mut undeclared, mut refused_beside_a_limit, mut untried) = (0, 0, 0, 0);
    for _ in 0..2_000 {
        let made = Made::random(&mut random, 3, false);
        let simple_type = &made.simple_type;
        for _ in 0..16 {
            let parts = (0..=random.below(3)).map(|_| PARTS[random.below(PARTS.len())]).collect::<Vec<_>>();
            let literal = parts.join(" ");
            let expected = made.read(&literal, &context);
            let assessment = simple_type.assess_in(&literal, &context);
            let read = assessment.as_ref().map(|assessment| {
                let items = assessment.value().items().iter().enumerate();
                let types = |index| assessment.item_type(index).unwrap_or(assessment.member_type()).nearest_built_in();
                items.map(|(index, item)| (item.clone(), types(index))).collect::<Read>()
            });
            match (&expected, &read) {
                (Ok(expected), Ok(read)) => {
                    let is_same = |(one, other): (&(Value, Datatype), &(Value, Datatype))| one.0.identical(&other.0) && one.1 == other.1;
                    assert!(
                        expected.len() == read.len() && expected.iter().zip(read).all(is_same),
                        "{literal:?} is {read:?}"
                    );
                    let value = Value::from(read.iter().map(|(item, _)| item.clone()).collect::<List>());
                    assert_ne!(simple_type.contains_in(&value, &context), Ok(false), "{literal:?}");
                    // A pattern of any part can leave the value without a canonical representation.
                    if let Ok(canonical) = simple_type.canonicalize_in(&literal, &context) {
                        assert!(made.read(&canonical, &context).is_ok(), "{literal:?} is written {canonical:?}");
                    }
                    accepted += 1;
                }
                (Err(expected), Err(error)) => {
                    assert_eq!(error.kind(), *expected, "{literal:?} as {simple_type}");
                    undeclared += usize::from(*expected == ErrorKind::Undeclared);
                }
                (_, _) => panic!("{literal:?} is {read:?}, expected {expected:?}"),
            }
            let answer = simple_type.validate_in(&literal, &context).map_err(|error| error.kind());
            match expected {
                Ok(_) => assert_eq!(answer, Ok(()), "{literal:?}"),
                Err(ErrorKind::Undeclared) => assert_eq!(answer, Err(ErrorKind::Undeclared), "{literal:?}"),
                // What a limit leaves open is a literal all the same, unless a name in it is not declared. An assertion needs the
                // value to tell.
                Err(kind) if is_open(kind) => {
                    let is_refused = made.misses_a_declaration(&literal, &context);
                    refused_beside_a_limit += usize::from(is_refused);
                    if made.has_facet(|test| matches!(test, Test::Assertion(_))) {
                        assert!(answer.is_err() || !is_refused, "{literal:?} is {answer:?}");
                    } else {
                        let expected = if is_refused { Err(ErrorKind::Undeclared) } else { Ok(()) };
                        assert_eq!(answer, expected, "{literal:?}");
                    }
                }
                Err(_) => assert!(answer.is_err_and(|kind| !is_open(kind)), "{literal:?} is {answer:?}"),
            }
            let answer = simple_type.contains_in(&value_of(&literal), &context).map_err(|error| error.kind());
            if answer == Err(ErrorKind::NoCanonicalForm) && made.has_asserted_list(false) {
                untried += 1;
            } else {
                assert_eq!(answer, made.has_text(&literal, &context), "the text {literal:?}");
            }
        }
    }
    assert!(
        accepted > 4_000 && undeclared > 100 && refused_beside_a_limit > 0 && untried < 50,
        "{accepted} literals have a value, {undeclared} a name without one, {refused_beside_a_limit} such a name beside a value beyond a limit, and {untried} texts are left open"
    );
}
