use crate::{error::EngineError, lexer::Kind, Value};
use super::{ast::{Expr, Stmt}, environment::{Environment, EnvironmentRef}};

enum Flow { Value(Value), Break, Continue }

pub(super) fn execute(statements: &[Stmt]) -> Result<Value, EngineError> {
    let environment = Environment::new();
    let mut last = Value::Null;
    for statement in statements {
        match execute_statement(statement, &environment)? {
            Flow::Value(value) => last = value,
            Flow::Break => return Err(EngineError("SyntaxError: 'break' outside a loop".into())),
            Flow::Continue => return Err(EngineError("SyntaxError: 'continue' outside a loop".into())),
        }
    }
    Ok(last)
}
fn execute_statement(statement: &Stmt, environment: &EnvironmentRef) -> Result<Flow, EngineError> {
    match statement {
        Stmt::Declaration { name, mutable, initializer } => {
            let value = evaluate(initializer, environment)?;
            Environment::define(environment, name.clone(), value.clone(), *mutable)?;
            Ok(Flow::Value(value))
        }
        Stmt::Expression(expr) => Ok(Flow::Value(evaluate(expr, environment)?)),
        Stmt::Block(statements) => {
            let child = Environment::child(environment.clone());
            let mut last = Value::Null;
            for statement in statements {
                match execute_statement(statement, &child)? {
                    Flow::Value(value) => last = value,
                    signal @ (Flow::Break | Flow::Continue) => return Ok(signal),
                }
            }
            Ok(Flow::Value(last))
        }
        Stmt::If { condition, then_branch, else_branch } => {
            if truthy(&evaluate(condition, environment)?) {
                execute_statement(then_branch, environment)
            } else if let Some(branch) = else_branch {
                execute_statement(branch, environment)
            } else {
                Ok(Flow::Value(Value::Null))
            }
        }
        Stmt::While { condition, body } => {
            let mut last = Value::Null;
            while truthy(&evaluate(condition, environment)?) {
                match execute_statement(body, environment)? {
                    Flow::Value(value) => last = value,
                    Flow::Break => break,
                    Flow::Continue => continue,
                }
            }
            Ok(Flow::Value(last))
        }
        Stmt::Break => Ok(Flow::Break),
        Stmt::Continue => Ok(Flow::Continue),
    }
}
fn evaluate(expr: &Expr, environment: &EnvironmentRef) -> Result<Value, EngineError> {
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Variable(name) => Environment::get(environment, name)
            .ok_or_else(|| EngineError(format!("ReferenceError: {name} is not defined"))),
        Expr::Assign { name, value } => {
            let value = evaluate(value, environment)?;
            Environment::assign(environment, name, value.clone())?;
            Ok(value)
        }
        Expr::Unary { operator, right } => {
            let value = evaluate(right, environment)?;
            match operator {
                Kind::Minus => match value {
                    Value::Number(n) => Ok(Value::Number(-n)),
                    _ => Err(EngineError("TypeError: unary '-' requires a number".into())),
                },
                Kind::Plus => match value {
                    Value::Number(_) => Ok(value),
                    _ => Err(EngineError("TypeError: unary '+' requires a number".into())),
                },
                Kind::Bang => Ok(Value::Boolean(!truthy(&value))),
                _ => Err(EngineError("Unsupported unary operator".into())),
            }
        }
        Expr::Binary { left, operator, right } => {
            let left = evaluate(left, environment)?;
            let right = evaluate(right, environment)?;
            apply(left, operator.clone(), right)
        }
    }
}
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Boolean(b) => *b,
        Value::Number(n) => *n != 0.0 && !n.is_nan(),
        Value::String(s) => !s.is_empty(),
    }
}
fn number(value: &Value) -> Result<f64, EngineError> {
    if let Value::Number(n) = value { Ok(*n) }
    else { Err(EngineError("TypeError: expected a number".into())) }
}
fn apply(a: Value, op: Kind, b: Value) -> Result<Value, EngineError> {
    use Kind::*;
    Ok(match op {
        Plus => match (a, b) {
            (Value::String(x), y) => Value::String(x + &y.to_string()),
            (x, Value::String(y)) => Value::String(x.to_string() + &y),
            (x, y) => Value::Number(number(&x)? + number(&y)?),
        },
        Minus => Value::Number(number(&a)? - number(&b)?),
        Star => Value::Number(number(&a)? * number(&b)?),
        Slash => Value::Number(number(&a)? / number(&b)?),
        Percent => Value::Number(number(&a)? % number(&b)?),
        EqualEqual => Value::Boolean(a == b),
        BangEqual => Value::Boolean(a != b),
        Less => Value::Boolean(number(&a)? < number(&b)?),
        LessEqual => Value::Boolean(number(&a)? <= number(&b)?),
        Greater => Value::Boolean(number(&a)? > number(&b)?),
        GreaterEqual => Value::Boolean(number(&a)? >= number(&b)?),
        _ => return Err(EngineError("Unsupported operator".into())),
    })
}
