//! The parser stack. A construct waits there for the next expression inside it, and takes the expression in once it is
//! complete.

use crate::{
    error::Limit,
    xpath::{
        MAX_NESTING,
        fault::{Refusal, StaticRule},
        lexer::{Symbol, Token},
        parser::{
            ExprKind,
            Parsed,
            Parser,
            Tree,
            operator::{Operation, Operator},
        },
        static_context::{ExpandedName, WrittenName},
        tree::{Branch, Conditional, Expr, Filter, Loop, Quantifier, Sign},
    },
};
use alloc::{boxed::Box, vec::Vec};

/// A construct on the parser stack. Everything in it has been read up to the next expression that it contains.
pub(super) enum Pending<'e> {
    /// Expressions separated by commas. The enclosure says what ends the list.
    Items(Enclosure, ExprList),
    /// The arguments of a function call. The position is that of the name of the function.
    Arguments(usize, WrittenName<'e>, ExprList),
    /// The expression after `then`. The tree is the test in front of it.
    Then(Branches, Tree),
    /// The expression after the last `else`.
    Else(Branches),
    /// The sequence after `in` that a variable is bound to. The variable is `None` when the prefix of its name is not bound.
    Source(LoopHeader, Option<ExpandedName<'e>>),
    /// The expression after `return` or `satisfies`.
    Body(LoopHeader),
    /// The operand after an operator.
    Operation(Operation),
    /// The operand after one or more signs, which come to this one.
    Sign(Sign),
    /// Another step of the path that starts with this one.
    Path(Tree),
}

/// The construct around a list of expressions that are separated by commas. It decides which token ends the list.
pub(super) enum Enclosure {
    /// The whole text, which ends with [`Token::End`].
    Text,
    /// A `ParenthesizedExpr` (production 46), which ends with a parenthesis.
    Parentheses,
    /// A `Predicate` (production 40), which ends with a bracket. The tree is the filtered expression, and the list has the
    /// predicates in front of this one.
    Predicate(Tree, ExprList),
    /// The test of an `IfExpr` (production 7), which ends with a parenthesis.
    Test(Branches),
}

/// Expressions that belong to one construct, with their common height.
#[derive(Default)]
pub(super) struct ExprList {
    /// The expressions in the order of the text.
    pub(super) exprs: Vec<Expr>,
    /// The height of the highest expression. 0 for an empty list.
    pub(super) height: usize,
}

/// The branches of an `IfExpr` that have been read. An `else if` adds one, and the last `else` is not among them.
#[derive(Default)]
pub(super) struct Branches {
    /// Each test with its result.
    branches: Vec<Branch>,
    /// The height of the highest test or result.
    height: usize,
}

/// Everything in front of `return` or `satisfies` in a `ForExpr` or a `QuantifiedExpr` (productions 4 to 6).
pub(super) struct LoopHeader {
    /// `some` or `every`. `None` for a `ForExpr`.
    quantifier: Option<Quantifier>,
    /// The number of variables in scope in front of the expression. The scope shrinks to it at the end of the expression.
    outer_variables: usize,
    /// The sequence that each variable is bound to.
    sources: Vec<Expr>,
    /// The height of each of these sequences.
    heights: Vec<usize>,
}

/// How the parser goes on once a step is complete.
pub(super) enum Next {
    /// It reads another operand, which can be an expression of this kind.
    Operand(ExprKind),
    /// It stops, because the text is complete.
    End(Tree),
}

/// The result of putting a complete expression into the construct on top of the stack.
enum Reduced {
    /// The construct is complete and is a `StepExpr`, so predicates and more steps can follow.
    Step(Tree),
    /// The construct is complete and is an `ExprSingle`, so nothing can follow that belongs to it.
    Single(Tree),
    /// The construct waits for another expression, or the whole text is complete.
    Next(Next),
}

impl Pending<'_> {
    /// An empty list of expressions that are separated by commas.
    pub(super) fn items(enclosure: Enclosure) -> Self {
        Pending::Items(enclosure, ExprList::default())
    }
}

impl ExprList {
    /// Adds an expression to the end of the list.
    pub(super) fn push(&mut self, part: Tree) {
        self.height = self.height.max(part.height);
        self.exprs.push(part.expr);
    }

    /// The comma expression with these operands and a last one. Without a comma the last operand is the whole expression.
    fn into_sequence(mut self, last: Tree) -> Parsed {
        if self.exprs.is_empty() {
            return Ok(last);
        }
        self.push(last);
        Tree::above(self.height, Expr::Sequence(self.exprs))
    }
}

impl Branches {
    /// Adds a test and the expression after its `then`.
    fn push(&mut self, test: Tree, result: Tree) {
        self.height = self.height.max(test.height).max(result.height);
        self.branches.push(Branch {
            test: test.expr,
            result: result.expr,
        });
    }

    /// The whole `IfExpr`, with the expression after the last `else`.
    fn finish(self, otherwise: Tree) -> Parsed {
        let conditional = Conditional {
            branches: self.branches,
            otherwise: otherwise.expr,
        };
        Tree::above(self.height.max(otherwise.height), Expr::If(Box::new(conditional)))
    }
}

impl LoopHeader {
    /// A header without variables, in front of which `outer_variables` are in scope.
    pub(super) fn new(quantifier: Option<Quantifier>, outer_variables: usize) -> LoopHeader {
        LoopHeader {
            quantifier,
            outer_variables,
            sources: Vec::new(),
            heights: Vec::new(),
        }
    }

    /// The keyword in front of the body.
    fn keyword(&self) -> &'static str {
        if self.quantifier.is_some() { "satisfies" } else { "return" }
    }

    /// The whole `ForExpr` or `QuantifiedExpr`, with this body.
    fn finish(self, body: Tree) -> Parsed {
        // Each variable adds a level inside the one before it. The level of the first variable is that of the whole
        // expression.
        let height = self.heights.into_iter().rev().fold(body.height, |inner, source| inner.max(source) + 1);
        let repeated = Box::new(Loop {
            sources: self.sources,
            body: body.expr,
        });
        let expr = match self.quantifier {
            Some(quantifier) => Expr::Quantified(quantifier, repeated),
            None => Expr::For(repeated),
        };
        Tree::above(height.saturating_sub(1), expr)
    }
}

impl Parser<'_> {
    /// Puts a complete step into the constructs on the stack, until one of them needs another operand.
    pub(super) fn reduce(&mut self, mut step: Tree) -> Result<Next, Refusal> {
        loop {
            if self.eat(Symbol::LeftBracket)? {
                self.stack.push(Pending::items(Enclosure::Predicate(step, ExprList::default())));
                return Ok(Next::Operand(ExprKind::Single));
            }
            if self.eat(Symbol::Slash)? || self.eat(Symbol::TwoSlashes)? {
                // Only the first step of a path matters, so the tree of a later one is dropped.
                if !matches!(self.stack.last(), Some(Pending::Path(_))) {
                    self.stack.push(Pending::Path(step));
                }
                return Ok(Next::Operand(ExprKind::Step));
            }
            let operand = self.reduce_operand(step)?;
            let Some(mut single) = self.reduce_operations(operand)? else {
                return Ok(Next::Operand(ExprKind::Unary));
            };
            step = loop {
                match self.reduce_single(single)? {
                    Reduced::Step(step) => break step,
                    Reduced::Single(outer) => single = outer,
                    Reduced::Next(next) => return Ok(next),
                }
            };
        }
    }

    /// Puts a complete step into the path that waits for it, and applies the signs in front of it.
    fn reduce_operand(&mut self, step: Tree) -> Parsed {
        let mut operand = step;
        if let Some(Pending::Path(first)) = self.stack.pop_if(|pending| matches!(pending, Pending::Path(_))) {
            // An axis step always raises an error, so the rest of its path is never evaluated.
            let is_axis_step = matches!(first.expr, Expr::Step);
            operand = if is_axis_step {
                first
            } else {
                Tree::above(first.height, Expr::Path(Box::new(first.expr)))?
            };
        }
        if let Some(Pending::Sign(sign)) = self.stack.pop_if(|pending| matches!(pending, Pending::Sign(_))) {
            operand = Tree::above(operand.height, Expr::Signed(sign, Box::new(operand.expr)))?;
        }
        Ok(operand)
    }

    /// Puts a complete operand into the operations that wait for it. Returns `None` when an operator follows that needs
    /// another operand.
    fn reduce_operations(&mut self, mut operand: Tree) -> Result<Option<Tree>, Refusal> {
        // The precedence of the last type operator of the operand, such as `cast as`.
        let mut type_operator = None;
        loop {
            let next = Operator::of(self.token);
            let is_complete = |pending: &mut Pending<'_>| matches!(pending, Pending::Operation(operation) if next.is_none_or(|next| operation.precedence() > next.precedence()));
            while let Some(Pending::Operation(operation)) = self.stack.pop_if(is_complete) {
                operand = operation.finish(operand)?;
            }
            let Some(next) = next else { return Ok(Some(operand)) };
            let precedence = next.precedence();
            if type_operator.is_some_and(|below| precedence >= below) {
                return Err(self.fault(StaticRule::Associativity).into());
            }
            let next = match next {
                Operator::Binary(next) => next,
                Operator::Type(operator) => {
                    operand = self.type_operation(operand, operator)?;
                    type_operator = Some(precedence);
                    continue;
                }
            };
            let is_alike = |pending: &mut Pending<'_>| matches!(pending, Pending::Operation(operation) if operation.precedence() == precedence);
            let operation = match self.stack.pop_if(is_alike) {
                Some(Pending::Operation(operation)) => operation.extend(operand, next).ok_or(self.fault(StaticRule::Associativity))?,
                Some(_) | None => Operation::new(operand, next),
            };
            self.advance()?;
            self.stack.push(Pending::Operation(operation));
            return Ok(None);
        }
    }

    /// Puts a complete `ExprSingle` into the construct on top of the stack.
    fn reduce_single(&mut self, single: Tree) -> Result<Reduced, Refusal> {
        let Some(pending) = self.stack.pop() else {
            return Ok(Reduced::Next(Next::End(single)));
        };
        let next = match pending {
            Pending::Items(enclosure, mut items) => {
                if !self.eat(Symbol::Comma)? {
                    let inner = items.into_sequence(single)?;
                    return self.reduce_enclosure(enclosure, inner);
                }
                items.push(single);
                Pending::Items(enclosure, items)
            }
            Pending::Arguments(position, name, mut arguments) => {
                arguments.push(single);
                if !self.eat(Symbol::Comma)? {
                    self.expect(Symbol::RightParenthesis)?;
                    return self.call(position, name, arguments).map(Reduced::Step);
                }
                Pending::Arguments(position, name, arguments)
            }
            Pending::Then(mut branches, test) => {
                self.expect_keyword("else")?;
                branches.push(test, single);
                // An `if` right after an `else` becomes another branch, so a long chain adds no levels.
                if self.eat_if()? {
                    Pending::items(Enclosure::Test(branches))
                } else {
                    Pending::Else(branches)
                }
            }
            Pending::Else(branches) => return branches.finish(single).map(Reduced::Single),
            Pending::Source(mut header, variable) => {
                header.sources.push(single.expr);
                header.heights.push(single.height);
                // Each variable adds a level, so more of them exceed the limit whatever follows. This also bounds the time to
                // find a variable, which goes through all of them.
                if self.scope.depth() == MAX_NESTING {
                    return Err(Limit::Nesting.into());
                }
                self.scope.bind(variable);
                if self.eat(Symbol::Comma)? {
                    self.source(header)?
                } else {
                    self.expect_keyword(header.keyword())?;
                    Pending::Body(header)
                }
            }
            Pending::Body(header) => {
                self.scope.unbind(header.outer_variables);
                return header.finish(single).map(Reduced::Single);
            }
            // An `ExprSingle` is only complete once all of its operands and steps are, so none of these waits here.
            Pending::Operation(_) | Pending::Sign(_) | Pending::Path(_) => return Ok(Reduced::Single(single)),
        };
        self.stack.push(next);
        Ok(Reduced::Next(Next::Operand(ExprKind::Single)))
    }

    /// Reads the token that ends a list of expressions, and completes the construct around the list.
    fn reduce_enclosure(&mut self, enclosure: Enclosure, inner: Tree) -> Result<Reduced, Refusal> {
        let next = match enclosure {
            Enclosure::Text => {
                if self.token != Token::End {
                    return Err(self.fault(StaticRule::Operator).into());
                }
                return Ok(Reduced::Next(Next::End(inner)));
            }
            Enclosure::Parentheses => {
                self.expect(Symbol::RightParenthesis)?;
                return Ok(Reduced::Step(inner));
            }
            Enclosure::Predicate(base, mut predicates) => {
                self.expect(Symbol::RightBracket)?;
                predicates.push(inner);
                if !self.eat(Symbol::LeftBracket)? {
                    return filtered(base, predicates).map(Reduced::Step);
                }
                Pending::items(Enclosure::Predicate(base, predicates))
            }
            Enclosure::Test(branches) => {
                self.expect(Symbol::RightParenthesis)?;
                self.expect_keyword("then")?;
                Pending::Then(branches, inner)
            }
        };
        self.stack.push(next);
        Ok(Reduced::Next(Next::Operand(ExprKind::Single)))
    }
}

/// The `FilterExpr` for a step with these predicates.
fn filtered(base: Tree, predicates: ExprList) -> Parsed {
    if matches!(base.expr, Expr::Step) {
        // An axis step always raises an error, so its predicates are never evaluated.
        return Ok(base);
    }
    let filter = Filter {
        base: base.expr,
        predicates: predicates.exprs,
    };
    Tree::above(base.height.max(predicates.height), Expr::Filter(Box::new(filter)))
}
