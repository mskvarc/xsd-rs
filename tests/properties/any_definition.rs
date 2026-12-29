//! Definitions of several levels, made from a series of choices.

use xsd_rs::{Context, Datatype, SimpleType, definition::Assertion};

/// Expressions that leave some literals out.
pub(crate) const PATTERNS: [&str; 7] = ["[0-9. ]*", ".*[^0].*", "[^+-]*", r"\S+", ".{1,9}", "[0-9]+(\\.[0-9]{2})?", ".*[A-Za-z].*"];

/// Tests about the items, their datatypes and the text of a value. The last one is an error for some values and false for
/// others.
const ASSERTIONS: [&str; 6] = [
    "count($value) ne 2",
    "every $i in $value satisfies not($i instance of integer)",
    "every $i in $value satisfies not($i instance of token)",
    "some $i in $value satisfies $i instance of yearMonthDuration or string-length(string($i)) gt 1",
    "every $i in $value satisfies not($i castable as boolean)",
    "$value = 1",
];

/// Where a definition comes from.
pub(crate) struct Definitions<'a> {
    /// Picks a number below the one that it gets.
    pub(crate) choose: &'a mut dyn FnMut(usize) -> usize,
    /// The values of the facets.
    pub(crate) literals: &'a [&'a str],
    /// The patterns.
    pub(crate) patterns: &'a [&'a str],
}

impl Definitions<'_> {
    /// A built-in datatype, or a definition of up to `depth` levels.
    pub(crate) fn datatype(&mut self, depth: usize) -> SimpleType {
        let simple_type = self.unrestricted(depth);
        if depth > 0 && self.number(2) == 0 {
            self.restricted(&simple_type)
        } else {
            simple_type
        }
    }

    /// A number below `bound`.
    fn number(&mut self, bound: usize) -> usize {
        (self.choose)(bound)
    }

    /// One of the texts, and the empty text where there is none.
    fn one_of<'t>(&mut self, texts: &[&'t str]) -> &'t str {
        let index = self.number(texts.len());
        texts.get(index).copied().unwrap_or_default()
    }

    /// A length of up to three.
    fn length(&mut self) -> u64 {
        [1, 0, 2, 3].get(self.number(4)).copied().unwrap_or_default()
    }

    /// A restriction by one facet or by two, or the base type itself where it does not take them.
    fn restricted(&mut self, base: &SimpleType) -> SimpleType {
        let names = Context::new().namespace("p", "http://example.org/");
        let mut step = base.restrict_in(&names);
        for _ in 0..=self.number(2) {
            step = match self.number(9) {
                0 => {
                    let count = 1 + self.number(5);
                    step.enumeration((0..count).map(|_| self.one_of(self.literals)).collect::<Vec<_>>())
                }
                1 => step.max_inclusive(self.one_of(self.literals)),
                2 => step.min_exclusive(self.one_of(self.literals)),
                3 => step.max_length(self.length()),
                4 => step.min_length(self.length()),
                5 | 6 => step.assertion(Assertion::new(self.one_of(&ASSERTIONS)).default_namespace("http://www.w3.org/2001/XMLSchema")),
                _ => step.pattern(self.one_of(self.patterns)),
            };
        }
        step.build().unwrap_or_else(|_| base.clone())
    }

    /// Any built-in datatype that validates a literal.
    fn built_in(&mut self) -> Datatype {
        let usable = |datatype: &Datatype| !datatype.is_special() && *datatype != Datatype::Notation;
        let datatypes = Datatype::all().into_iter().filter(usable).collect::<Vec<_>>();
        let index = self.number(datatypes.len());
        datatypes.get(index).copied().unwrap_or(Datatype::String)
    }

    /// A built-in datatype that is no list, or a restriction of one.
    fn atomic(&mut self) -> SimpleType {
        let datatype = self.built_in();
        let datatype = SimpleType::from(datatype.item_type().unwrap_or(datatype));
        if self.number(2) == 0 { self.restricted(&datatype) } else { datatype }
    }

    /// A built-in datatype, or a list or a union of definitions with one level less.
    fn unrestricted(&mut self, depth: usize) -> SimpleType {
        let kind = self.number(4);
        if depth == 0 || kind == 0 {
            return self.built_in().into();
        }
        let count = 1 + self.number(3);
        let is_list = kind == 1;
        let member_types = (0..count)
            .map(|_| if is_list { self.atomic() } else { self.datatype(depth - 1) })
            .collect::<Vec<_>>();
        let union = SimpleType::union_of(member_types);
        let definition = if is_list { union.and_then(SimpleType::list_of) } else { union };
        assert!(definition.is_ok(), "{definition:?}");
        definition.unwrap_or_else(|_| Datatype::String.into())
    }
}
