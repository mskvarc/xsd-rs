//! The parser of literals, variables and the context item, and the trees for function calls and casts (XPath 2.0 sections 3.1
//! and 3.10.2).

use crate::{
    Datatype,
    error::ErrorKind,
    numeric::{Decimal, Double},
    xpath::{
        casts,
        error_code::ErrorCode,
        fault::{Fault, StaticRule},
        functions::{Function, matching::literal_pattern},
        item::{AtomicType, Item},
        lexer::{Symbol, Token},
        parser::{Parsed, Parser, Tree, pending::ExprList},
        static_context::{Callee, WrittenName},
        tree::{Expr, OnEmpty, SingleType},
    },
};
use alloc::{boxed::Box, string::String};

impl Parser<'_> {
    /// Reads a `PrimaryExpr` (production 41) that contains no other expression.
    pub(super) fn primary(&mut self) -> Parsed {
        let expr = match self.token {
            Token::Integer(literal) => constant(Item::integer(self.number(literal)?)),
            Token::Decimal(literal) => constant(Item::new(self.number(literal)?, AtomicType::DECIMAL)),
            Token::Double(literal) => constant(Item::new(self.double(literal)?, AtomicType::DOUBLE)),
            Token::Text { content, quote } => constant(Item::text(string_value(content, quote))),
            Token::Symbol(Symbol::Dot) => Expr::ContextItem,
            Token::Symbol(Symbol::Dollar) => return self.variable(),
            Token::Name(_) | Token::PrefixedName(..) | Token::AnyLocalName(_) | Token::AnyNamespace(_) | Token::Symbol(_) | Token::End | Token::Faulty(_) => {
                return Err(self.fault(StaticRule::Operand).into());
            }
        };
        self.advance()?;
        Ok(Tree::leaf(expr))
    }

    /// The value of an `IntegerLiteral` or a `DecimalLiteral`. Both are literals of `xs:decimal` as well.
    fn number(&self, literal: &str) -> Result<Decimal, Fault> {
        literal.parse().map_err(|_| self.fault(StaticRule::Operand))
    }

    /// The value of a `DoubleLiteral`, which is a literal of `xs:double` as well.
    fn double(&self, literal: &str) -> Result<Double, Fault> {
        literal.parse().map_err(|_| self.fault(StaticRule::Operand))
    }

    /// Reads a `VarRef` (production 44).
    fn variable(&mut self) -> Parsed {
        self.advance()?;
        let position = self.start;
        let name = self.written_name()?;
        let variable = self.scope.variable(name);
        let expr = self.resolved(position, variable).map_or(Expr::EMPTY, Expr::Variable);
        Ok(Tree::leaf(expr))
    }

    /// The tree of a `FunctionCall` (production 48) with these arguments. The name of the function is at `position`.
    pub(super) fn call(&mut self, position: usize, name: WrittenName<'_>, mut arguments: ExprList) -> Parsed {
        let height = arguments.height;
        let callee = self.scope.function(name, arguments.exprs.len());
        let expr = match self.resolved(position, callee) {
            Some(Callee::Function(function)) => {
                self.prepare_pattern(function, &arguments.exprs);
                Expr::Call(function, arguments.exprs)
            }
            Some(Callee::Constructor(atomic_type)) => {
                let target = SingleType {
                    atomic_type,
                    empty: OnEmpty::Keep,
                };
                self.cast(position, arguments.exprs.pop().unwrap_or(Expr::EMPTY), target)
            }
            None => Expr::EMPTY,
        };
        Tree::above(height, expr)
    }

    /// Compiles the regular expression of a call when a string literal gives it, so that the evaluation finds it compiled.
    fn prepare_pattern(&mut self, function: &Function, arguments: &[Expr]) {
        if let Some((pattern, flags)) = literal_pattern(function, arguments) {
            self.patterns.prepare(pattern, flags, self.scope.limits().pattern_size);
        }
    }

    /// The tree of a cast to the type that is named at `position`. A string literal that is cast to `xs:QName` is resolved
    /// right here, because its prefix is one of the static context (section 3.10.2).
    pub(super) fn cast(&mut self, position: usize, operand: Expr, target: SingleType) -> Expr {
        match self.name_of_literal(&operand, target) {
            Some(Ok(name)) => constant(name),
            Some(Err(ErrorKind::Lexical)) => Expr::Raise(ErrorCode::INVALID_VALUE),
            Some(Err(_)) => {
                self.resolved(position, Err::<(), _>(StaticRule::PrefixInLiteral));
                operand
            }
            None => Expr::CastAs(Box::new(operand), target),
        }
    }

    /// The `xs:QName` that a string literal stands for. `None` when the operand is not a string literal, or when the target
    /// type is not `xs:QName`.
    pub(super) fn name_of_literal(&self, operand: &Expr, target: SingleType) -> Option<Result<Item<'static>, ErrorKind>> {
        let Expr::Constant(literal) = operand else { return None };
        let literal = literal.as_text().filter(|_| target.atomic_type == AtomicType::BuiltIn(Datatype::QName))?;
        Some(casts::name(literal, self.scope.namespaces()).map_err(|error| error.kind()))
    }
}

/// The tree of an expression whose value is always this item.
pub(super) fn constant(item: Item<'static>) -> Expr {
    Expr::Constant(Box::new(item))
}

/// The value of a string literal. A doubled quotation mark stands for a single one, and every kind of line break stands for a
/// line feed (section A.2.3.1).
fn string_value(content: &str, quote: char) -> String {
    let doubled = String::from_iter([quote, quote]);
    let text = content.replace(&doubled, quote.encode_utf8(&mut [0; 4]));
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text
    }
}
