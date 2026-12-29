//! The operators after an operand with their precedence, and the trees that they make (XPath 2.0 appendix A.4).

use crate::xpath::{
    fault::Refusal,
    lexer::{Symbol, Token},
    operators::{ArithmeticOperator, Relation},
    parser::{Parsed, Parser, Tree, primary::constant},
    tree::{Calculation, Expr, Operands},
};
use alloc::{boxed::Box, vec, vec::Vec};

/// An operator after an operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Operator {
    /// An operator with another operand after it.
    Binary(BinaryOperator),
    /// An operator with a type after it.
    Type(TypeOperator),
}

/// An operator between two operands. The variants differ in what several operators in a row mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BinaryOperator {
    /// An associative operator, so any number of operands makes one list.
    List(ListOperator),
    /// `+`, `-`, `*`, `div`, `idiv` or `mod`. Operators of one precedence are applied from left to right.
    Arithmetic(ArithmeticOperator),
    /// An operator that is not associative, so another one of its precedence cannot follow.
    Pair(PairOperator),
}

/// An associative operator, whose operands make one list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListOperator {
    /// `or`.
    Or,
    /// `and`.
    And,
    /// `union` or `|`.
    Union,
    /// `intersect` or `except`.
    IntersectExcept,
}

/// An operator that is not associative and has exactly two operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PairOperator {
    /// `eq`, `ne`, `lt`, `le`, `gt` or `ge`.
    ValueComparison(Relation),
    /// `=`, `!=`, `<`, `<=`, `>` or `>=`.
    GeneralComparison(Relation),
    /// `is`, `<<` or `>>`.
    NodeComparison,
    /// `to`.
    To,
}

/// An operator with a type after it. The keyword that starts it is given with each variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TypeOperator {
    /// `instance`, with `of` after it.
    InstanceOf,
    /// `treat`, with `as` after it.
    TreatAs,
    /// `castable`, with `as` after it.
    CastableAs,
    /// `cast`, with `as` after it.
    CastAs,
}

/// The precedence of an operator. A later variant binds tighter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Precedence {
    /// `or`.
    Or,
    /// `and`.
    And,
    /// The comparisons.
    Comparison,
    /// `to`.
    Range,
    /// `+` and `-`.
    Additive,
    /// `*`, `div`, `idiv` and `mod`.
    Multiplicative,
    /// `union` and `|`.
    Union,
    /// `intersect` and `except`.
    IntersectExcept,
    /// `instance of`.
    InstanceOf,
    /// `treat as`.
    TreatAs,
    /// `castable as`.
    CastableAs,
    /// `cast as`.
    CastAs,
}

impl Operator {
    /// The operator that a token stands for after an operand. `None` for a token that is not an operator.
    pub(super) fn of(token: Token<'_>) -> Option<Operator> {
        match token {
            Token::Name(keyword) => TypeOperator::of_keyword(keyword)
                .map(Operator::Type)
                .or(BinaryOperator::of_keyword(keyword).map(Operator::Binary)),
            Token::Symbol(symbol) => BinaryOperator::of_symbol(symbol).map(Operator::Binary),
            Token::Integer(_)
            | Token::Decimal(_)
            | Token::Double(_)
            | Token::Text { .. }
            | Token::PrefixedName(..)
            | Token::AnyLocalName(_)
            | Token::AnyNamespace(_)
            | Token::End
            | Token::Faulty(_) => None,
        }
    }

    /// The precedence of the operator.
    pub(super) fn precedence(self) -> Precedence {
        match self {
            Operator::Binary(operator) => operator.precedence(),
            Operator::Type(operator) => operator.precedence(),
        }
    }
}

impl BinaryOperator {
    /// The operator with this keyword.
    fn of_keyword(keyword: &str) -> Option<BinaryOperator> {
        Some(match keyword {
            "or" => BinaryOperator::List(ListOperator::Or),
            "and" => BinaryOperator::List(ListOperator::And),
            "union" => BinaryOperator::List(ListOperator::Union),
            "intersect" | "except" => BinaryOperator::List(ListOperator::IntersectExcept),
            "div" => BinaryOperator::Arithmetic(ArithmeticOperator::Divide),
            "idiv" => BinaryOperator::Arithmetic(ArithmeticOperator::IntegerDivide),
            "mod" => BinaryOperator::Arithmetic(ArithmeticOperator::Modulo),
            "eq" => BinaryOperator::Pair(PairOperator::ValueComparison(Relation::Equal)),
            "ne" => BinaryOperator::Pair(PairOperator::ValueComparison(Relation::NotEqual)),
            "lt" => BinaryOperator::Pair(PairOperator::ValueComparison(Relation::Less)),
            "le" => BinaryOperator::Pair(PairOperator::ValueComparison(Relation::LessOrEqual)),
            "gt" => BinaryOperator::Pair(PairOperator::ValueComparison(Relation::Greater)),
            "ge" => BinaryOperator::Pair(PairOperator::ValueComparison(Relation::GreaterOrEqual)),
            "is" => BinaryOperator::Pair(PairOperator::NodeComparison),
            "to" => BinaryOperator::Pair(PairOperator::To),
            _other => return None,
        })
    }

    /// The operator with this symbol.
    fn of_symbol(symbol: Symbol) -> Option<BinaryOperator> {
        Some(match symbol {
            Symbol::Bar => BinaryOperator::List(ListOperator::Union),
            Symbol::Plus => BinaryOperator::Arithmetic(ArithmeticOperator::Add),
            Symbol::Minus => BinaryOperator::Arithmetic(ArithmeticOperator::Subtract),
            Symbol::Star => BinaryOperator::Arithmetic(ArithmeticOperator::Multiply),
            Symbol::Equal => BinaryOperator::Pair(PairOperator::GeneralComparison(Relation::Equal)),
            Symbol::NotEqual => BinaryOperator::Pair(PairOperator::GeneralComparison(Relation::NotEqual)),
            Symbol::Less => BinaryOperator::Pair(PairOperator::GeneralComparison(Relation::Less)),
            Symbol::LessOrEqual => BinaryOperator::Pair(PairOperator::GeneralComparison(Relation::LessOrEqual)),
            Symbol::Greater => BinaryOperator::Pair(PairOperator::GeneralComparison(Relation::Greater)),
            Symbol::GreaterOrEqual => BinaryOperator::Pair(PairOperator::GeneralComparison(Relation::GreaterOrEqual)),
            Symbol::Precedes | Symbol::Follows => BinaryOperator::Pair(PairOperator::NodeComparison),
            Symbol::TwoColons
            | Symbol::TwoDots
            | Symbol::TwoSlashes
            | Symbol::LeftParenthesis
            | Symbol::RightParenthesis
            | Symbol::LeftBracket
            | Symbol::RightBracket
            | Symbol::Comma
            | Symbol::Dollar
            | Symbol::At
            | Symbol::Dot
            | Symbol::Slash
            | Symbol::Question => return None,
        })
    }

    /// The precedence of the operator.
    fn precedence(self) -> Precedence {
        match self {
            BinaryOperator::List(ListOperator::Or) => Precedence::Or,
            BinaryOperator::List(ListOperator::And) => Precedence::And,
            BinaryOperator::List(ListOperator::Union) => Precedence::Union,
            BinaryOperator::List(ListOperator::IntersectExcept) => Precedence::IntersectExcept,
            BinaryOperator::Arithmetic(ArithmeticOperator::Add | ArithmeticOperator::Subtract) => Precedence::Additive,
            BinaryOperator::Arithmetic(
                ArithmeticOperator::Multiply | ArithmeticOperator::Divide | ArithmeticOperator::IntegerDivide | ArithmeticOperator::Modulo,
            ) => Precedence::Multiplicative,
            BinaryOperator::Pair(PairOperator::To) => Precedence::Range,
            BinaryOperator::Pair(PairOperator::ValueComparison(_) | PairOperator::GeneralComparison(_) | PairOperator::NodeComparison) => {
                Precedence::Comparison
            }
        }
    }
}

impl TypeOperator {
    /// The operator that starts with this keyword.
    fn of_keyword(keyword: &str) -> Option<TypeOperator> {
        Some(match keyword {
            "instance" => TypeOperator::InstanceOf,
            "treat" => TypeOperator::TreatAs,
            "castable" => TypeOperator::CastableAs,
            "cast" => TypeOperator::CastAs,
            _other => return None,
        })
    }

    /// The precedence of the operator.
    fn precedence(self) -> Precedence {
        match self {
            TypeOperator::InstanceOf => Precedence::InstanceOf,
            TypeOperator::TreatAs => Precedence::TreatAs,
            TypeOperator::CastableAs => Precedence::CastableAs,
            TypeOperator::CastAs => Precedence::CastAs,
        }
    }
}

/// One or more operators of the same precedence with their operands. The operand after the last operator is still missing.
pub(super) struct Operation {
    /// The operands that are complete, and the operators.
    operands: PendingOperands,
    /// The height of the highest operand so far.
    height: usize,
}

/// The complete operands of an [`Operation`], with the operator in front of the missing one.
enum PendingOperands {
    /// The operands of an associative operator.
    List(Vec<Expr>, ListOperator),
    /// The operands of arithmetic operators, which are applied from left to right.
    Arithmetic(Calculation, ArithmeticOperator),
    /// The left operand of an operator that has two.
    Pair(Expr, PairOperator),
}

impl Operation {
    /// An operation with its first operand and the operator after it.
    pub(super) fn new(left: Tree, operator: BinaryOperator) -> Operation {
        let operands = match operator {
            BinaryOperator::List(operator) => PendingOperands::List(vec![left.expr], operator),
            BinaryOperator::Arithmetic(operator) => {
                let calculation = Calculation {
                    first: left.expr,
                    rest: Vec::new(),
                };
                PendingOperands::Arithmetic(calculation, operator)
            }
            BinaryOperator::Pair(operator) => PendingOperands::Pair(left.expr, operator),
        };
        Operation { operands, height: left.height }
    }

    /// The precedence of the operators.
    pub(super) fn precedence(&self) -> Precedence {
        match &self.operands {
            PendingOperands::List(_, operator) => BinaryOperator::List(*operator),
            PendingOperands::Arithmetic(_, operator) => BinaryOperator::Arithmetic(*operator),
            PendingOperands::Pair(_, operator) => BinaryOperator::Pair(*operator),
        }
        .precedence()
    }

    /// The operation with one more operand and another operator of the same precedence after it. `None` when the operators
    /// are not associative.
    pub(super) fn extend(self, operand: Tree, next: BinaryOperator) -> Option<Operation> {
        let operands = match (self.operands, next) {
            // Every associative operator has a precedence of its own, so the two operators are the same.
            (PendingOperands::List(mut operands, _), BinaryOperator::List(next)) => {
                operands.push(operand.expr);
                PendingOperands::List(operands, next)
            }
            (PendingOperands::Arithmetic(mut calculation, operator), BinaryOperator::Arithmetic(next)) => {
                calculation.rest.push((operator, operand.expr));
                PendingOperands::Arithmetic(calculation, next)
            }
            (_, _) => return None,
        };
        Some(Operation {
            operands,
            height: self.height.max(operand.height),
        })
    }

    /// The tree of the operation with its last operand.
    pub(super) fn finish(self, last: Tree) -> Parsed {
        let expr = match self.operands {
            PendingOperands::List(mut operands, operator) => {
                operands.push(last.expr);
                match operator {
                    ListOperator::Or => Expr::Or(operands),
                    ListOperator::And => Expr::And(operands),
                    ListOperator::Union | ListOperator::IntersectExcept => Expr::CombinedNodes(operands),
                }
            }
            PendingOperands::Arithmetic(mut calculation, operator) => {
                calculation.rest.push((operator, last.expr));
                Expr::Arithmetic(Box::new(calculation))
            }
            PendingOperands::Pair(left, operator) => {
                let operands = Box::new(Operands { left, right: last.expr });
                match operator {
                    PairOperator::ValueComparison(relation) => Expr::ValueComparison(relation, operands),
                    PairOperator::GeneralComparison(relation) => Expr::GeneralComparison(relation, operands),
                    PairOperator::NodeComparison => Expr::NodeComparison(operands),
                    PairOperator::To => Expr::Range(operands),
                }
            }
        };
        Tree::above(self.height.max(last.height), expr)
    }
}

impl Parser<'_> {
    /// Reads the type after an operator that takes one (productions 16 to 19), and returns the tree of the operation.
    pub(super) fn type_operation(&mut self, left: Tree, operator: TypeOperator) -> Result<Tree, Refusal> {
        self.advance()?;
        self.expect_keyword(if operator == TypeOperator::InstanceOf { "of" } else { "as" })?;
        let position = self.start;
        let expr = match operator {
            TypeOperator::InstanceOf => Expr::InstanceOf(Box::new(left.expr), self.sequence_type()?),
            TypeOperator::TreatAs => Expr::TreatAs(Box::new(left.expr), self.sequence_type()?),
            TypeOperator::CastableAs => {
                let target = self.single_type()?;
                match self.name_of_literal(&left.expr, target) {
                    Some(name) => constant(name.is_ok().into()),
                    None => Expr::CastableAs(Box::new(left.expr), target),
                }
            }
            TypeOperator::CastAs => {
                let target = self.single_type()?;
                self.cast(position, left.expr, target)
            }
        };
        Tree::above(left.height, expr)
    }
}
