//! The parser, which turns the tokens of an expression into a tree (XPath 2.0 appendix A.1).
//!
//! The parser does not recurse. It keeps the constructs that are not complete on a stack of its own, so no text overflows the
//! stack of the thread, however deep it nests. The height of the tree is limited, because the evaluator does recurse.

use crate::{
    error::Limit,
    xpath::{
        Expression,
        MAX_NESTING,
        fault::{Fault, Refusal, StaticRule},
        lexer::{Lexer, Symbol, Token},
        parser::pending::{Enclosure, Next, Pending},
        patterns::Patterns,
        program::Program,
        static_context::{Scope, StaticContext, WrittenName},
        tree::Expr,
    },
};
use alloc::{string::String, vec::Vec};

mod operator;
mod pending;
mod primary;
mod sequence_type;
mod step;

/// Parses an expression and resolves its names. An unknown name is only reported when the whole text has no syntax error.
pub(super) fn parse(expression: &str, context: StaticContext<'_>) -> Result<Expression, Refusal> {
    let mut lexer = Lexer::new(expression);
    let (start, token) = lexer.next();
    let mut parser = Parser {
        lexer,
        token,
        start,
        scope: Scope::new(context),
        unknown_name: None,
        stack: Vec::new(),
        patterns: Patterns::default(),
    };
    let tree = parser.tree()?;
    if let Some(fault) = parser.unknown_name {
        return Err(fault.into());
    }
    Ok(Expression {
        program: Program::of(&tree.expr),
        tree: tree.expr,
        height: tree.height,
        patterns: parser.patterns,
        base_uri: context.base_uri.map(String::from),
    })
}

/// A parser in the middle of an expression.
struct Parser<'e> {
    /// The lexer, which has read up to the end of the next token.
    lexer: Lexer<'e>,
    /// The next token, which has been read and not consumed.
    token: Token<'e>,
    /// The byte offset of the next token.
    start: usize,
    /// The names that can be used at the next token.
    scope: Scope<'e>,
    /// The error for the first unknown name.
    unknown_name: Option<Fault>,
    /// The constructs that are not complete, from the outermost to the innermost.
    stack: Vec<Pending<'e>>,
    /// The regular expressions that string literals give, in their compiled form.
    patterns: Patterns,
}

/// An expression with its height.
struct Tree {
    /// The expression.
    expr: Expr,
    /// The number of levels in the expression. A literal has one.
    height: usize,
}

/// The result of parsing an expression.
type Parsed = Result<Tree, Refusal>;

impl Tree {
    /// An expression of one level, which contains no other one.
    fn leaf(expr: Expr) -> Tree {
        Tree { expr, height: 1 }
    }

    /// An expression whose operands have this height at most. The error is that it would exceed the limit of nesting.
    fn above(height: usize, expr: Expr) -> Parsed {
        if height < MAX_NESTING {
            Ok(Tree { expr, height: height + 1 })
        } else {
            Err(Limit::Nesting.into())
        }
    }
}

/// The kind of expression that the grammar allows next. Each kind includes the ones after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExprKind {
    /// An `ExprSingle` (production 3), as after a comma.
    Single,
    /// A `UnaryExpr` (production 20), as after an operator.
    Unary,
    /// A `StepExpr` (production 27), as after a slash.
    Step,
}

impl<'e> Parser<'e> {
    /// Reads the whole text and returns its tree.
    fn tree(&mut self) -> Parsed {
        self.stack.push(Pending::items(Enclosure::Text));
        let mut expected = ExprKind::Single;
        loop {
            let step = self.step(expected)?;
            match self.reduce(step)? {
                Next::Operand(next) => expected = next,
                Next::End(tree) => return Ok(tree),
            }
        }
    }

    /// The token after the next one.
    fn lookahead(&self) -> Token<'e> {
        self.lexer.clone().next().1
    }

    /// Consumes the next token, or reports that the text there is not a token.
    fn advance(&mut self) -> Result<(), Fault> {
        if let Token::Faulty(fault) = self.token {
            return Err(fault);
        }
        (self.start, self.token) = self.lexer.next();
        Ok(())
    }

    /// Consumes the next token when it is this symbol. Returns whether it is.
    fn eat(&mut self, symbol: Symbol) -> Result<bool, Fault> {
        let is_next = self.token == Token::Symbol(symbol);
        if is_next {
            self.advance()?;
        }
        Ok(is_next)
    }

    /// Consumes this symbol, or reports that it is missing.
    fn expect(&mut self, symbol: Symbol) -> Result<(), Fault> {
        if self.eat(symbol)? {
            Ok(())
        } else {
            Err(self.fault(StaticRule::Expected(symbol.text())))
        }
    }

    /// Consumes this keyword, or reports that it is missing.
    fn expect_keyword(&mut self, keyword: &'static str) -> Result<(), Fault> {
        if self.token == Token::Name(keyword) {
            self.advance()
        } else {
            Err(self.fault(StaticRule::Expected(keyword)))
        }
    }

    /// Reads a `QName` (production 78).
    fn written_name(&mut self) -> Result<WrittenName<'e>, Fault> {
        let (prefix, local_part) = if let Token::Name(local_part) = self.token {
            (None, local_part)
        } else if let Token::PrefixedName(prefix, local_part) = self.token {
            (Some(prefix), local_part)
        } else {
            return Err(self.fault(StaticRule::Name));
        };
        self.advance()?;
        Ok(WrittenName { prefix, local_part })
    }

    /// The result of resolving the name at `position`. `None` when the name is unknown. The first error of this kind is kept
    /// until the end of the text.
    fn resolved<T>(&mut self, position: usize, found: Result<T, StaticRule>) -> Option<T> {
        found.map_err(|rule| self.unknown_name.get_or_insert(Fault { position, rule })).ok()
    }

    /// The syntax error at the next token, which breaks this rule.
    fn fault(&self, rule: StaticRule) -> Fault {
        let at_token = Fault { position: self.start, rule };
        match self.token {
            // A literal with an error inside it is treated like any other literal. Where no literal can stand, the error is
            // that it stands there.
            Token::Faulty(fault) if fault.position == self.start || rule == StaticRule::Operand => fault,
            Token::Faulty(_)
            | Token::Integer(_)
            | Token::Decimal(_)
            | Token::Double(_)
            | Token::Text { .. }
            | Token::Name(_)
            | Token::PrefixedName(..)
            | Token::AnyLocalName(_)
            | Token::AnyNamespace(_)
            | Token::Symbol(_)
            | Token::End => at_token,
        }
    }
}
