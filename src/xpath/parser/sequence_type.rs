//! The parser of sequence types and kind tests (XPath 2.0 section 2.5.3).
//!
//! No item is a node, so no kind test ever matches. The parser checks the syntax and the names of a kind test, and drops
//! them.

use crate::xpath::{
    fault::{Fault, StaticRule},
    item::AtomicType,
    lexer::{Symbol, Token},
    parser::Parser,
    sequence_type::{ItemType, Occurrence, SequenceType},
    static_context::WrittenName,
    tree::{OnEmpty, SingleType},
};

/// What the grammar allows between the parentheses of a kind test.
#[derive(Clone, Copy, Debug)]
enum KindTestContent {
    /// Nothing, as in `text()`.
    Nothing,
    /// A name or a string literal, or nothing, as in `processing-instruction()`.
    Target,
    /// A test of an element, or nothing, as in `document-node()`.
    Element,
    /// A name and a type, or nothing, as in `attribute()`. The type of an element can have a `?` after it.
    NameAndType(Nillable),
    /// The name of the declaration of an element, as in `schema-element(a)`.
    ElementDeclaration,
    /// The name of the declaration of an attribute, as in `schema-attribute(a)`.
    AttributeDeclaration,
}

/// Whether the type in a kind test can have a `?`, which says that nilled elements match as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nillable {
    /// The type can have a `?`.
    Yes,
    /// The type cannot have a `?`.
    No,
}

impl KindTestContent {
    /// The content of the kind test with this name. `None` when no kind test has the name.
    fn of(kind_test: &str) -> Option<KindTestContent> {
        Some(match kind_test {
            "node" | "text" | "comment" => KindTestContent::Nothing,
            "processing-instruction" => KindTestContent::Target,
            "document-node" => KindTestContent::Element,
            "element" => KindTestContent::NameAndType(Nillable::Yes),
            "attribute" => KindTestContent::NameAndType(Nillable::No),
            "schema-element" => KindTestContent::ElementDeclaration,
            "schema-attribute" => KindTestContent::AttributeDeclaration,
            _other => return None,
        })
    }
}

impl Parser<'_> {
    /// Reads a `SequenceType` (production 50).
    pub(super) fn sequence_type(&mut self) -> Result<SequenceType, Fault> {
        if self.token == Token::Name("empty-sequence") && self.is_before_parenthesis() {
            self.empty_parentheses()?;
            return Ok(SequenceType::Empty);
        }
        let item_type = self.item_type()?;
        let occurrence = if self.eat(Symbol::Question)? {
            Occurrence::ZeroOrOne
        } else if self.eat(Symbol::Star)? {
            Occurrence::ZeroOrMore
        } else if self.eat(Symbol::Plus)? {
            Occurrence::OneOrMore
        } else {
            Occurrence::One
        };
        Ok(SequenceType::Items(item_type, occurrence))
    }

    /// Reads an `ItemType` (production 52).
    fn item_type(&mut self) -> Result<ItemType, Fault> {
        if self.token == Token::Name("item") && self.is_before_parenthesis() {
            self.empty_parentheses()?;
            return Ok(ItemType::Any);
        }
        if self.kind_test()? {
            return Ok(ItemType::Node);
        }
        let position = self.start;
        let name = self.written_name()?;
        let atomic_type = self.scope.atomic_type(name);
        Ok(self.resolved(position, atomic_type).map_or(ItemType::Any, ItemType::Atomic))
    }

    /// Reads a `SingleType` (production 49).
    pub(super) fn single_type(&mut self) -> Result<SingleType, Fault> {
        let position = self.start;
        let name = self.written_name()?;
        let target = self.scope.target_type(name);
        // An expression with an unknown name gives no tree in the end, so any type can take its place.
        let atomic_type = self.resolved(position, target).unwrap_or(AtomicType::STRING);
        let empty = if self.eat(Symbol::Question)? { OnEmpty::Keep } else { OnEmpty::Refuse };
        Ok(SingleType { atomic_type, empty })
    }

    /// Reads a `KindTest` (production 54). Returns whether the next token starts one.
    pub(super) fn kind_test(&mut self) -> Result<bool, Fault> {
        let Token::Name(name) = self.token else { return Ok(false) };
        let Some(content) = KindTestContent::of(name) else { return Ok(false) };
        if !self.is_before_parenthesis() {
            return Ok(false);
        }
        self.advance()?;
        self.advance()?;
        match content {
            KindTestContent::Nothing => {}
            KindTestContent::Target => {
                if matches!(self.token, Token::Name(_) | Token::Text { .. } | Token::Faulty(_)) {
                    self.advance()?;
                }
            }
            KindTestContent::Element => {
                // Only these two kind tests can stand inside a document test, so the recursion is one level deep.
                if matches!(self.token, Token::Name("element" | "schema-element")) {
                    self.kind_test()?;
                }
            }
            KindTestContent::NameAndType(nillable) => self.name_and_type(nillable)?,
            KindTestContent::ElementDeclaration => {
                let position = self.start;
                let name = self.written_name()?;
                self.check_name(position, name);
                self.resolved(position, Err::<(), _>(StaticRule::Declaration));
            }
            KindTestContent::AttributeDeclaration => {
                let position = self.start;
                let name = self.written_name()?;
                let is_declared = self.scope.check_attribute_declaration(name);
                self.resolved(position, is_declared);
            }
        }
        self.expect(Symbol::RightParenthesis)?;
        Ok(true)
    }

    /// Reads what stands between the parentheses of an `ElementTest` or an `AttributeTest` (productions 60 and 64).
    fn name_and_type(&mut self, nillable: Nillable) -> Result<(), Fault> {
        if self.token == Token::Symbol(Symbol::RightParenthesis) {
            return Ok(());
        }
        if !self.eat(Symbol::Star)? {
            let position = self.start;
            let name = self.written_name()?;
            self.check_name(position, name);
        }
        if self.eat(Symbol::Comma)? {
            let position = self.start;
            let name = self.written_name()?;
            let is_known = self.scope.check_schema_type(name);
            self.resolved(position, is_known);
            if nillable == Nillable::Yes {
                self.eat(Symbol::Question)?;
            }
        }
        Ok(())
    }

    /// Checks that the prefix of a name is bound. The name is the one of a node, so nothing else about it matters.
    pub(super) fn check_name(&mut self, position: usize, name: WrittenName<'_>) {
        let expanded = self.scope.expand(name, None).map(|_| ());
        self.resolved(position, expanded);
    }

    /// Whether the token after the next one is an opening parenthesis.
    fn is_before_parenthesis(&self) -> bool {
        self.lookahead() == Token::Symbol(Symbol::LeftParenthesis)
    }

    /// Consumes a name and the empty parentheses after it.
    fn empty_parentheses(&mut self) -> Result<(), Fault> {
        self.advance()?;
        self.expect(Symbol::LeftParenthesis)?;
        self.expect(Symbol::RightParenthesis)
    }
}
