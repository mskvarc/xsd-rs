//! The parser of steps, and of everything that can stand in front of a step (XPath 2.0 sections 3.1 and 3.2).

use crate::xpath::{
    fault::{Fault, StaticRule},
    lexer::{Symbol, Token},
    parser::{
        ExprKind,
        Parsed,
        Parser,
        Tree,
        pending::{Branches, Enclosure, ExprList, LoopHeader, Pending},
    },
    static_context::WrittenName,
    tree::{Expr, Quantifier, Sign},
};

/// The names of the axes (productions 30 and 33).
const AXES: [&str; 13] = [
    "ancestor",
    "ancestor-or-self",
    "attribute",
    "child",
    "descendant",
    "descendant-or-self",
    "following",
    "following-sibling",
    "namespace",
    "parent",
    "preceding",
    "preceding-sibling",
    "self",
];

/// The names that cannot be the name of a function without a prefix (appendix A.3). Those of the kind tests are left out
/// here.
const RESERVED_NAMES: [&str; 4] = ["empty-sequence", "if", "item", "typeswitch"];

impl<'e> Parser<'e> {
    /// Reads up to the end of the next step that contains no other expression. Every construct in front of it goes onto the
    /// parser stack.
    pub(super) fn step(&mut self, mut expected: ExprKind) -> Parsed {
        loop {
            if expected == ExprKind::Single && self.open_single()? {
                continue;
            }
            if expected != ExprKind::Step {
                self.open_sign()?;
                if self.eat(Symbol::Slash)? {
                    if !self.is_start_of_step() {
                        return self.lone_slash();
                    }
                    self.stack.push(Pending::Path(Tree::leaf(Expr::Step)));
                } else if self.eat(Symbol::TwoSlashes)? {
                    self.stack.push(Pending::Path(Tree::leaf(Expr::Step)));
                }
            }
            if self.eat(Symbol::LeftParenthesis)? {
                if self.eat(Symbol::RightParenthesis)? {
                    return Ok(Tree::leaf(Expr::EMPTY));
                }
                self.stack.push(Pending::items(Enclosure::Parentheses));
            } else if self.axis_step()? {
                return Ok(Tree::leaf(Expr::Step));
            } else if matches!(self.token, Token::Name(_) | Token::PrefixedName(..)) {
                let position = self.start;
                let name = self.written_name()?;
                self.expect(Symbol::LeftParenthesis)?;
                if self.eat(Symbol::RightParenthesis)? {
                    return self.call(position, name, ExprList::default());
                }
                self.stack.push(Pending::Arguments(position, name, ExprList::default()));
            } else {
                return self.primary();
            }
            expected = ExprKind::Single;
        }
    }

    /// The tree of a slash without a path after it (production 25). It is not a step, so neither a predicate nor another
    /// slash can follow.
    fn lone_slash(&self) -> Parsed {
        if [Symbol::LeftBracket, Symbol::Slash, Symbol::TwoSlashes]
            .map(Token::Symbol)
            .contains(&self.token)
        {
            return Err(self.fault(StaticRule::Operator).into());
        }
        Ok(Tree::leaf(Expr::Step))
    }

    /// Reads the start of a `ForExpr`, a `QuantifiedExpr` or an `IfExpr` (productions 4 to 7) and puts it onto the parser
    /// stack. Returns whether the next token starts one.
    fn open_single(&mut self) -> Result<bool, Fault> {
        if self.eat_if()? {
            self.stack.push(Pending::items(Enclosure::Test(Branches::default())));
            return Ok(true);
        }
        let Token::Name(name @ ("for" | "some" | "every")) = self.token else {
            return Ok(false);
        };
        if self.lookahead() != Token::Symbol(Symbol::Dollar) {
            return Ok(false);
        }
        let quantifier = match name {
            "some" => Some(Quantifier::Some),
            "every" => Some(Quantifier::Every),
            _for => None,
        };
        self.advance()?;
        let source = self.source(LoopHeader::new(quantifier, self.scope.depth()))?;
        self.stack.push(source);
        Ok(true)
    }

    /// Consumes the `if` and the parenthesis of an `IfExpr`. Returns whether the next token starts one.
    pub(super) fn eat_if(&mut self) -> Result<bool, Fault> {
        let is_next = self.token == Token::Name("if") && self.lookahead() == Token::Symbol(Symbol::LeftParenthesis);
        if is_next {
            self.advance()?;
            self.advance()?;
        }
        Ok(is_next)
    }

    /// Reads a variable and the keyword `in`, up to the sequence that the variable is bound to.
    pub(super) fn source(&mut self, header: LoopHeader) -> Result<Pending<'e>, Fault> {
        self.expect(Symbol::Dollar)?;
        let position = self.start;
        let name = self.written_name()?;
        let variable = self.scope.expand(name, None);
        let variable = self.resolved(position, variable);
        self.expect_keyword("in")?;
        Ok(Pending::Source(header, variable))
    }

    /// Reads all signs in front of an operand and puts the one that they come to onto the parser stack.
    fn open_sign(&mut self) -> Result<(), Fault> {
        let mut sign = None;
        loop {
            sign = if self.eat(Symbol::Plus)? {
                sign.or(Some(Sign::Plus))
            } else if self.eat(Symbol::Minus)? {
                Some(if sign == Some(Sign::Minus) { Sign::Plus } else { Sign::Minus })
            } else {
                break;
            };
        }
        self.stack.extend(sign.map(Pending::Sign));
        Ok(())
    }

    /// Whether the next token can start a step. A slash in front of it then starts a path (section A.1.2).
    fn is_start_of_step(&self) -> bool {
        match self.token {
            Token::Integer(_)
            | Token::Decimal(_)
            | Token::Double(_)
            | Token::Text { .. }
            | Token::Name(_)
            | Token::PrefixedName(..)
            | Token::AnyLocalName(_)
            | Token::AnyNamespace(_)
            | Token::Faulty(_) => true,
            Token::Symbol(symbol) => [Symbol::LeftParenthesis, Symbol::Dollar, Symbol::At, Symbol::Dot, Symbol::TwoDots, Symbol::Star].contains(&symbol),
            Token::End => false,
        }
    }

    /// Reads an `AxisStep` (production 28) without its predicates. Returns whether the next token starts one.
    fn axis_step(&mut self) -> Result<bool, Fault> {
        // Only a name needs the token after it to be understood. An error in that token must not be reported for another one.
        let is_name = matches!(self.token, Token::Name(_) | Token::PrefixedName(..));
        let next = if is_name { self.lookahead() } else { Token::End };
        match (self.token, next) {
            (Token::Symbol(Symbol::TwoDots), _) => self.advance()?,
            (Token::Symbol(Symbol::At), _) => {
                self.advance()?;
                self.node_test()?;
            }
            (Token::Name(axis), Token::Symbol(Symbol::TwoColons)) => {
                if !AXES.contains(&axis) {
                    return Err(self.fault(StaticRule::Axis));
                }
                self.advance()?;
                self.advance()?;
                self.node_test()?;
            }
            (Token::Name(name), Token::Symbol(Symbol::LeftParenthesis)) => {
                if RESERVED_NAMES.contains(&name) {
                    return Err(self.fault(StaticRule::ReservedName));
                }
                if !self.kind_test()? {
                    return Ok(false);
                }
            }
            (Token::PrefixedName(..), Token::Symbol(Symbol::LeftParenthesis)) => return Ok(false),
            (Token::Name(_) | Token::PrefixedName(..) | Token::AnyLocalName(_) | Token::AnyNamespace(_) | Token::Symbol(Symbol::Star), _) => {
                self.node_test()?;
            }
            _other => return Ok(false),
        }
        Ok(true)
    }

    /// Reads a `NodeTest` (production 35).
    fn node_test(&mut self) -> Result<(), Fault> {
        if self.kind_test()? {
            return Ok(());
        }
        let position = self.start;
        let prefix = match self.token {
            Token::Symbol(Symbol::Star) | Token::AnyNamespace(_) | Token::Name(_) => None,
            Token::AnyLocalName(prefix) | Token::PrefixedName(prefix, _) => Some(prefix),
            Token::Integer(_) | Token::Decimal(_) | Token::Double(_) | Token::Text { .. } | Token::Symbol(_) | Token::End | Token::Faulty(_) => {
                return Err(self.fault(StaticRule::NodeTest));
            }
        };
        self.advance()?;
        self.check_name(position, WrittenName { prefix, local_part: "" });
        Ok(())
    }
}
