use crate::{error::EngineError, interpreter::{environment::Environment,evaluator::{apply,truthy}}, lexer::{Kind,Lexer,Token}, Value};

pub struct Interpreter { tokens: Vec<Token>, pos: usize, environment: Environment }
impl Interpreter {
    pub(crate) fn new(tokens:Vec<Token>)->Self { Self{tokens,pos:0,environment:Environment::default()} }
    pub fn from_source(source:&str)->Result<Self,EngineError>{Ok(Self::new(Lexer::new(source).scan()?))}
    pub fn execute(mut self)->Result<Value,EngineError>{
        let mut last=Value::Null;
        while self.peek()!=&Kind::Eof {
            if self.eat(&Kind::Let) {
                last=self.declaration(true)?;
            } else if self.eat(&Kind::Const) {
                last=self.declaration(false)?;
            } else {
                last=self.expression(0)?;
            }
            self.eat(&Kind::Semicolon);
            if self.peek()!=&Kind::Eof && !self.can_start_statement() {
                return self.fail("Expected ';' between statements");
            }
        }
        Ok(last)
    }
    fn declaration(&mut self, mutable:bool)->Result<Value,EngineError>{
        let name=match self.advance(){Kind::Name(n)=>n,_=>return self.fail("Expected variable name")};
        if !self.eat(&Kind::Equal){return self.fail("Expected '=' after variable name");}
        let value=self.expression(0)?;
        self.environment.define(name,value.clone(),mutable)?;
        Ok(value)
    }
    fn can_start_statement(&self)->bool{
        matches!(self.peek(),Kind::Let|Kind::Const|Kind::Name(_)|Kind::Number(_)|Kind::String(_)|Kind::True|Kind::False|Kind::Null|Kind::LeftParen|Kind::Bang|Kind::Minus|Kind::Plus)
    }
    fn peek(&self)->&Kind{&self.tokens[self.pos].kind}
    fn advance(&mut self)->Kind{let k=self.tokens[self.pos].kind.clone();if k!=Kind::Eof{self.pos+=1;}k}
    fn eat(&mut self,k:&Kind)->bool{if std::mem::discriminant(self.peek())==std::mem::discriminant(k){self.advance();true}else{false}}
    fn fail<T>(&self,msg:&str)->Result<T,EngineError>{let t=&self.tokens[self.pos];Err(EngineError(format!("{msg} at {}:{}",t.line,t.column)))}
    fn expression(&mut self,min_bp:u8)->Result<Value,EngineError>{
        let token=self.advance();
        let mut lhs=match token{
            Kind::Number(n)=>Value::Number(n),Kind::String(s)=>Value::String(s),
            Kind::True=>Value::Boolean(true),Kind::False=>Value::Boolean(false),Kind::Null=>Value::Null,
            Kind::Name(name)=>{
                if self.peek()==&Kind::Equal && min_bp==0 {
                    self.advance();
                    let value=self.expression(0)?;
                    self.environment.assign(&name,value.clone())?;
                    value
                } else {
                    self.environment.get(&name).ok_or_else(||EngineError(format!("ReferenceError: {name} is not defined")))?
                }
            },
            Kind::Minus=>match self.expression(9)?{Value::Number(n)=>Value::Number(-n),_=>return self.fail("Unary '-' requires a number")},
            Kind::Plus=>self.expression(9)?,Kind::Bang=>Value::Boolean(!truthy(&self.expression(9)?)),
            Kind::LeftParen=>{let v=self.expression(0)?;if !self.eat(&Kind::RightParen){return self.fail("Expected ')'");}v},
            _=>return self.fail("Expected expression"),
        };
        loop{
            let (left_bp,right_bp)=match self.peek(){
                Kind::EqualEqual|Kind::BangEqual=>(1,2),
                Kind::Less|Kind::LessEqual|Kind::Greater|Kind::GreaterEqual=>(3,4),
                Kind::Plus|Kind::Minus=>(5,6),Kind::Star|Kind::Slash|Kind::Percent=>(7,8),_=>break,
            };
            if left_bp<min_bp{break;}
            let op=self.advance();let rhs=self.expression(right_bp)?;lhs=apply(lhs,op,rhs)?;
        }
        Ok(lhs)
    }
}
