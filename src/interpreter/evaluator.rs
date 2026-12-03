use crate::{error::EngineError, lexer::Kind, Value};

pub(super) fn truthy(v:&Value)->bool {
    match v { Value::Null=>false, Value::Boolean(b)=>*b, Value::Number(n)=>*n!=0.0&&!n.is_nan(), Value::String(s)=>!s.is_empty() }
}
fn number(v:&Value)->Result<f64,EngineError> {
    if let Value::Number(n)=v {Ok(*n)} else {Err(EngineError("TypeError: expected a number".into()))}
}
pub(super) fn apply(a:Value,op:Kind,b:Value)->Result<Value,EngineError> {
    use Kind::*;
    Ok(match op {
        Plus=>match(a,b){(Value::String(x),y)=>Value::String(x+y.to_string().as_str()),(x,Value::String(y))=>Value::String(x.to_string()+&y),(x,y)=>Value::Number(number(&x)?+number(&y)?)},
        Minus=>Value::Number(number(&a)?-number(&b)?), Star=>Value::Number(number(&a)?*number(&b)?),
        Slash=>Value::Number(number(&a)?/number(&b)?), Percent=>Value::Number(number(&a)?%number(&b)?),
        EqualEqual=>Value::Boolean(a==b), BangEqual=>Value::Boolean(a!=b),
        Less=>Value::Boolean(number(&a)?<number(&b)?), LessEqual=>Value::Boolean(number(&a)?<=number(&b)?),
        Greater=>Value::Boolean(number(&a)?>number(&b)?), GreaterEqual=>Value::Boolean(number(&a)?>=number(&b)?),
        _=>return Err(EngineError("Unsupported operator".into())),
    })
}
