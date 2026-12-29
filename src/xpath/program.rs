//! Tests that calculate with small integers and compare them, as a list of steps on a stack of numbers.
//!
//! Most tests of assertions are of this kind, such as `$value mod 2 = 0` and `string-length($value) le 60`. The program of a test
//! gives the answer of the evaluator, or it leaves the test to it. That is the case for every error, for an integer of more than 18
//! digits, and for an answer that the budget might forbid.
//!
//! A test whose results could need more than 64 bits for some integer of 18 digits has no program at all. So the number of digits
//! of a value decides how it is asked, and never the size of the number.

use crate::{
    Value,
    definition::Limits,
    xpath::{
        item::AtomicType,
        operators::{ArithmeticOperator, Relation},
        tree::{Expr, Loop, Operands, Quantifier, Sign, Variable},
    },
};
use alloc::vec::Vec;

/// The most numbers that wait for an operator at once.
const HEIGHT: usize = 8;

/// The most steps of a program.
const LENGTH: usize = 32;

/// The smallest number with more digits than a program takes, which are 18.
const NINETEEN_DIGITS: u64 = 1_000_000_000_000_000_000;

/// More digits than a product of two numbers has. An evaluator that may use so many never runs out of digits.
const DIGITS: u64 = 40;

/// A test as a program.
#[derive(Debug)]
pub(super) struct Program {
    /// What the program asks about.
    subject: Subject,
    /// The steps. After the last one the stack has one number, which is 0 when the test is false.
    steps: Vec<Step>,
}

/// What a program asks about.
#[derive(Clone, Copy, Debug)]
enum Subject {
    /// The value, which has to be a single item.
    Value,
    /// Each item of the value in turn.
    Items(Quantifier),
}

/// A step of a program. It takes its operands from the top of the stack and leaves its result there. The truth is 1 and what is
/// false is 0.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// A number.
    Number(i64),
    /// The value or the item, which has to be an integer.
    Subject,
    /// The number of characters of the value or the item, which has to be a string.
    Length,
    /// A calculation with two integers.
    Calculate(ArithmeticOperator),
    /// A comparison of two integers.
    Compare(Relation),
    /// The negative of an integer.
    Negate,
    /// Whether an integer is not zero.
    Truth,
    /// Whether what is on the top is false.
    Not,
    /// Whether both are true.
    And,
    /// Whether one of the two is true.
    Or,
}

/// The type of the number that a step leaves on the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// An `xs:integer` that is not farther from zero than this.
    Integer(u64),
    /// An `xs:boolean`.
    Boolean,
}

/// A program while it is written.
struct Writer {
    /// The steps so far.
    steps: Vec<Step>,
    /// The variable that stands for the value or the item.
    subject: Variable,
}

impl Program {
    /// The program of a test. `None` for a test that has something else than integers, or too much of it.
    pub(super) fn of(test: &Expr) -> Option<Program> {
        let (subject, variable, body) = if let Expr::Quantified(quantifier, repeated) = test {
            let Loop { sources, body } = &**repeated;
            let [Expr::Variable(Variable::Outside(0))] = sources.as_slice() else {
                return None;
            };
            (Subject::Items(*quantifier), Variable::Inside(0), body)
        } else {
            (Subject::Value, Variable::Outside(0), test)
        };
        let mut writer = Writer {
            steps: Vec::new(),
            subject: variable,
        };
        writer.truth(body, 0)?;
        Some(Program { subject, steps: writer.steps })
    }

    /// Whether the test holds for a value with these items. `None` leaves the answer to the evaluator.
    pub(super) fn holds(&self, items: &[Value], limits: &Limits) -> Option<bool> {
        let assertions = &limits.assertions;
        // An evaluator takes no more than four steps for each of the program, and one for 64 bytes of a text. The sign of a number
        // costs it the digits as built text.
        let most = 4 * (self.steps.len() as u64 + 1);
        let rounds = items.len() as u64 + 1;
        if assertions.digits < DIGITS || assertions.steps / most < rounds || assertions.built_text / (8 * most) < rounds {
            return None;
        }
        let mut left = assertions.steps - most * (items.len() as u64);
        let mut run = |item: &Value| self.run(item, &mut left);
        match (self.subject, items) {
            (Subject::Value, [item]) => run(item),
            (Subject::Value, _) => None,
            (Subject::Items(quantifier), items) => {
                let decisive = quantifier == Quantifier::Some;
                for item in items {
                    if run(item)? == decisive {
                        return Some(decisive);
                    }
                }
                Some(!decisive)
            }
        }
    }

    /// Runs the program for one item. `left` is how many bytes of texts may still be read, counted in steps of the evaluator.
    fn run(&self, item: &Value, left: &mut u64) -> Option<bool> {
        let mut stack = [0_i64; HEIGHT];
        let mut height = 0;
        for step in &self.steps {
            // What two operands leave takes the place of the first one.
            let result = match step {
                Step::Number(number) => *number,
                Step::Subject => integer_of(item)?,
                Step::Length => length_of(item, left)?,
                Step::Calculate(operator) => {
                    let (one, other) = operands(&stack, &mut height)?;
                    calculate(*operator, one, other)?
                }
                Step::Compare(relation) => {
                    let (one, other) = operands(&stack, &mut height)?;
                    relation.holds(Some(one.cmp(&other))).into()
                }
                Step::And => {
                    let (one, other) = operands(&stack, &mut height)?;
                    one & other
                }
                Step::Or => {
                    let (one, other) = operands(&stack, &mut height)?;
                    one | other
                }
                Step::Negate => operand(&stack, &mut height)?.checked_neg()?,
                Step::Truth => (operand(&stack, &mut height)? != 0).into(),
                Step::Not => (operand(&stack, &mut height)? == 0).into(),
            };
            *stack.get_mut(height)? = result;
            height += 1;
        }
        Some(*stack.first()? != 0)
    }
}

/// Takes the number from the top of the stack.
#[inline]
fn operand(stack: &[i64; HEIGHT], height: &mut usize) -> Option<i64> {
    *height = height.checked_sub(1)?;
    stack.get(*height).copied()
}

/// Takes two numbers from the top of the stack, in the order in which they came there.
#[inline]
fn operands(stack: &[i64; HEIGHT], height: &mut usize) -> Option<(i64, i64)> {
    let other = operand(stack, height)?;
    Some((operand(stack, height)?, other))
}

/// The integer of an item. `None` for one of more than 18 digits, and for any other value.
#[inline]
fn integer_of(item: &Value) -> Option<i64> {
    let Value::Decimal(number) = item else { return None };
    match number.in_128_bits()? {
        (integer, 0) => i64::try_from(integer).ok().filter(|integer| integer.unsigned_abs() < NINETEEN_DIGITS),
        _ => None,
    }
}

/// The number of characters of an item.
#[inline]
fn length_of(item: &Value, left: &mut u64) -> Option<i64> {
    let Value::String(text) = item else { return None };
    *left = left.checked_sub(text.len() as u64 / 64)?;
    i64::try_from(text.chars().count())
        .ok()
        .filter(|length| length.unsigned_abs() < NINETEEN_DIGITS)
}

/// The result of an operator on two integers. `None` for one that does not fit, and for a division by zero.
#[inline]
fn calculate(operator: ArithmeticOperator, one: i64, other: i64) -> Option<i64> {
    match operator {
        ArithmeticOperator::Add => one.checked_add(other),
        ArithmeticOperator::Subtract => one.checked_sub(other),
        ArithmeticOperator::Multiply => one.checked_mul(other),
        ArithmeticOperator::IntegerDivide => one.checked_div(other),
        ArithmeticOperator::Modulo => one.checked_rem(other),
        // The quotient is a decimal number.
        ArithmeticOperator::Divide => None,
    }
}

/// How far from zero the result of an operator can be when its operands are not farther from it than `one` and `other`. `None` when
/// 64 bits might not hold it, and for a quotient that is a decimal number.
fn most_of(operator: ArithmeticOperator, one: u64, other: u64) -> Option<u64> {
    let most = match operator {
        ArithmeticOperator::Add | ArithmeticOperator::Subtract => one.checked_add(other)?,
        ArithmeticOperator::Multiply => one.checked_mul(other)?,
        ArithmeticOperator::IntegerDivide => one,
        ArithmeticOperator::Modulo => one.min(other),
        ArithmeticOperator::Divide => return None,
    };
    (most <= i64::MAX.unsigned_abs()).then_some(most)
}

impl Writer {
    /// Adds a step.
    fn push(&mut self, step: Step) -> Option<()> {
        (self.steps.len() < LENGTH).then(|| self.steps.push(step))
    }

    /// Writes the effective boolean value of an expression. `height` numbers are on the stack before it.
    fn truth(&mut self, expr: &Expr, height: usize) -> Option<()> {
        match self.expression(expr, height)? {
            Kind::Boolean => Some(()),
            Kind::Integer(_) => self.push(Step::Truth),
        }
    }

    /// Writes an expression whose value is an integer, and says how far from zero it can be.
    fn integer(&mut self, expr: &Expr, height: usize) -> Option<u64> {
        match self.expression(expr, height)? {
            Kind::Integer(most) => Some(most),
            Kind::Boolean => None,
        }
    }

    /// Writes an expression, and says what it leaves on the stack.
    fn expression(&mut self, expr: &Expr, height: usize) -> Option<Kind> {
        if height >= HEIGHT {
            return None;
        }
        match expr {
            Expr::Constant(item) => {
                let is_integer = item.atomic_type() == AtomicType::INTEGER;
                let number = integer_of(item.value()).filter(|_| is_integer)?;
                self.push(Step::Number(number))?;
                Some(Kind::Integer(number.unsigned_abs()))
            }
            Expr::Variable(variable) if self.is_subject(*variable) => {
                self.push(Step::Subject)?;
                Some(Kind::Integer(NINETEEN_DIGITS - 1))
            }
            Expr::Arithmetic(calculation) => {
                let mut most = self.integer(&calculation.first, height)?;
                for (operator, operand) in &calculation.rest {
                    most = most_of(*operator, most, self.integer(operand, height + 1)?)?;
                    self.push(Step::Calculate(*operator))?;
                }
                Some(Kind::Integer(most))
            }
            Expr::Signed(Sign::Minus, operand) => {
                let most = self.integer(operand, height)?;
                self.push(Step::Negate)?;
                Some(Kind::Integer(most))
            }
            Expr::ValueComparison(relation, operands) | Expr::GeneralComparison(relation, operands) => {
                let Operands { left, right } = &**operands;
                self.integer(left, height)?;
                self.integer(right, height + 1)?;
                self.push(Step::Compare(*relation))?;
                Some(Kind::Boolean)
            }
            Expr::And(operands) => self.logical(operands, Step::And, height),
            Expr::Or(operands) => self.logical(operands, Step::Or, height),
            Expr::Call(function, arguments) => match (function.name, arguments.as_slice()) {
                ("not", [argument]) => {
                    self.truth(argument, height)?;
                    self.push(Step::Not)?;
                    Some(Kind::Boolean)
                }
                ("true", []) => self.push(Step::Number(1)).map(|()| Kind::Boolean),
                ("false", []) => self.push(Step::Number(0)).map(|()| Kind::Boolean),
                ("string-length", [Expr::Variable(variable)]) if self.is_subject(*variable) => {
                    self.push(Step::Length)?;
                    Some(Kind::Integer(NINETEEN_DIGITS - 1))
                }
                _ => None,
            },
            // The evaluator takes a step for a plus. A program would have none for it, so it could not count that one.
            Expr::Signed(Sign::Plus, _)
            | Expr::Raise(_)
            | Expr::Variable(_)
            | Expr::ContextItem
            | Expr::Step
            | Expr::Path(_)
            | Expr::Filter(_)
            | Expr::Sequence(_)
            | Expr::Range(_)
            | Expr::CombinedNodes(_)
            | Expr::NodeComparison(_)
            | Expr::If(_)
            | Expr::For(_)
            | Expr::Quantified(_, _)
            | Expr::InstanceOf(_, _)
            | Expr::TreatAs(_, _)
            | Expr::CastableAs(_, _)
            | Expr::CastAs(_, _) => None,
        }
    }

    /// Writes the operands of `and` or `or` with the step that joins each one to those before it.
    ///
    /// The evaluator stops at the operand that decides, and the program goes on. It has the same answer, because an operand that
    /// fails has none.
    fn logical(&mut self, operands: &[Expr], join: Step, height: usize) -> Option<Kind> {
        let (first, rest) = operands.split_first()?;
        self.truth(first, height)?;
        for operand in rest {
            self.truth(operand, height + 1)?;
            self.push(join)?;
        }
        Some(Kind::Boolean)
    }

    /// Whether the variable stands for the value or the item that the program asks about.
    fn is_subject(&self, variable: Variable) -> bool {
        match (self.subject, variable) {
            (Variable::Outside(index), Variable::Outside(other)) | (Variable::Inside(index), Variable::Inside(other)) => index == other,
            (Variable::Outside(_), Variable::Inside(_)) | (Variable::Inside(_), Variable::Outside(_)) => false,
        }
    }
}
