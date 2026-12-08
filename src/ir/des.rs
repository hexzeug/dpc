use std::str::Chars;

use lexgen::lexer;
use lexgen_util::Loc;
use thiserror::Error;

use crate::ir::des::DeserError::ParsingError;

use super::ir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    // identifiers
    Uid(&'static str),
    // literals
    IntLit(&'static str),
    // punctuation
    Comma,
    // keywords
    I1,
    I8,
    I32,
    Ptr,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Cmp,
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
    Alloca,
    Load,
    Store,
}

#[derive(Debug, Error)]
pub enum DeserError {
    #[error("unexpected character at {}:{}", .0.line, .0.col)]
    LexingError(Loc),
    #[error("unexpected eof")]
    Eof,
    #[error("unexpected token '{:?}' at {}:{}", .0, .1.line, .1.col)]
    ParsingError(Token, Loc),
    #[error("overflowing integer literal '{}' at {}:{} (expected i{})", .0, .2.line, .2.col, .1)]
    IntOverflow(&'static str, u8, Loc),
}

lexer!(
    Lexer -> Token;

    let id = ['a' - 'z' 'A' - 'Z' '0' - '9' '_' '$']+;
    let whitespace = [' ' '\t'];
    let newline = '\n' | "\r\n";

    rule Init {
        $whitespace,
        "i1" = Token::I1,
        "i8" = Token::I8,
        "i32" = Token::I32,
        "ptr" = Token::Ptr,
        "add" = Token::Add,
        "sub" = Token::Sub,
        "mul" = Token::Mul,
        "div" = Token::Div,
        "mod" = Token::Mod,
        "cmp" = Token::Cmp,
        "lt" = Token::Lt,
        "le" = Token::Le,
        "eq" = Token::Eq,
        "ne" = Token::Ne,
        "ge" = Token::Ge,
        "gt" = Token::Gt,
        "alloca" = Token::Alloca,
        "load" = Token::Load,
        "store" = Token::Store,
        ',' = Token::Comma,
        '%' $id => |lexer| {
            let uid: String = lexer.match_().chars().skip(1).collect();
            lexer.return_(Token::Uid(Box::leak(uid.into_boxed_str())))
        },
        ['0' - '9']+ => |lexer| {
            let int = lexer.match_().to_owned();
            lexer.return_(Token::IntLit(Box::leak(int.into_boxed_str())))
        },
    }
);

pub struct Deser<'a> {
    lexer: std::iter::Peekable<Lexer<'a, Chars<'a>>>,
}

impl<'a> Deser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            lexer: Lexer::new(input).peekable(),
        }
    }

    fn is_eof(&mut self) -> bool {
        self.lexer.peek().is_none()
    }

    fn lexeme(&mut self) -> Result<(Loc, Token, Loc), DeserError> {
        match self.lexer.peek() {
            Some(Err(e)) => Err(DeserError::LexingError(e.location)),
            Some(Ok(lexeme)) => Ok(*lexeme),
            None => Err(DeserError::Eof),
        }
    }

    fn token(&mut self) -> Result<Token, DeserError> {
        Ok(self.lexeme()?.1)
    }

    fn start_loc(&mut self) -> Result<Loc, DeserError> {
        Ok(self.lexeme()?.0)
    }

    fn advance(&mut self) {
        self.lexer.next();
    }

    fn consume(&mut self, token: Token) -> Result<(), DeserError> {
        (self.token()? == token)
            .then_some(self.advance())
            .ok_or(DeserError::ParsingError(token, self.start_loc()?))
    }

    // Grammar Rules

    fn parse_op(&mut self, ty: ir::Ty) -> Result<ir::Op, DeserError> {
        match self.token()? {
            Token::Uid(uid) => {
                self.advance();
                Ok(ir::Op::Vreg(ir::Lid(uid)))
            }
            Token::IntLit(s) => {
                self.advance();
                match ty {
                    ir::Ty::I1 => match s {
                        "0" => Ok(ir::Op::I1(false)),
                        "1" => Ok(ir::Op::I1(true)),
                        _ => Err(DeserError::IntOverflow(s, 1, self.start_loc()?)),
                    },
                    ir::Ty::I8 => match s.parse() {
                        Ok(i) => Ok(ir::Op::I8(i)),
                        Err(_) => Err(DeserError::IntOverflow(s, 8, self.start_loc()?)),
                    },
                    ir::Ty::I32 => match s.parse() {
                        Ok(i) => Ok(ir::Op::I32(i)),
                        Err(_) => Err(DeserError::IntOverflow(s, 32, self.start_loc()?)),
                    },
                    ir::Ty::Ptr => Err(DeserError::ParsingError(
                        Token::IntLit(s),
                        self.start_loc()?,
                    )),
                }
            }
            t => Err(DeserError::ParsingError(t, self.start_loc()?)),
        }
    }

    fn parse_ty(&mut self) -> Result<ir::Ty, DeserError> {
        match self.token()? {
            Token::I1 => {
                self.advance();
                Ok(ir::Ty::I1)
            }
            Token::I8 => {
                self.advance();
                Ok(ir::Ty::I8)
            }
            Token::I32 => {
                self.advance();
                Ok(ir::Ty::I32)
            }
            Token::Ptr => {
                self.advance();
                Ok(ir::Ty::Ptr)
            }
            t => Err(DeserError::ParsingError(t, self.start_loc()?)),
        }
    }

    fn parse_bop(&mut self, bo: ir::Bo) -> Result<ir::Is, DeserError> {
        let ty = self.parse_ty()?;
        let l = self.parse_op(ty)?;
        self.consume(Token::Comma)?;
        let r = self.parse_op(ty)?;
        Ok(ir::Is::Bop { op: bo, ty, l, r })
    }

    fn parse_co(&mut self) -> Result<ir::Co, DeserError> {
        match self.token()? {
            Token::Lt => {
                self.advance();
                Ok(ir::Co::Lt)
            }
            Token::Le => {
                self.advance();
                Ok(ir::Co::Le)
            }
            Token::Eq => {
                self.advance();
                Ok(ir::Co::Eq)
            }
            Token::Ne => {
                self.advance();
                Ok(ir::Co::Ne)
            }
            Token::Ge => {
                self.advance();
                Ok(ir::Co::Ge)
            }
            Token::Gt => {
                self.advance();
                Ok(ir::Co::Gt)
            }
            t => Err(ParsingError(t, self.start_loc()?)),
        }
    }

    fn try_parse_is(&mut self) -> Result<Option<ir::Is>, DeserError> {
        match self.token()? {
            Token::Add => {
                self.advance();
                Ok(Some(self.parse_bop(ir::Bo::Add)?))
            }
            Token::Sub => {
                self.advance();
                Ok(Some(self.parse_bop(ir::Bo::Sub)?))
            }
            Token::Mul => {
                self.advance();
                Ok(Some(self.parse_bop(ir::Bo::Mul)?))
            }
            Token::Div => {
                self.advance();
                Ok(Some(self.parse_bop(ir::Bo::Div)?))
            }
            Token::Mod => {
                self.advance();
                Ok(Some(self.parse_bop(ir::Bo::Mod)?))
            }
            Token::Cmp => {
                self.advance();
                let co = self.parse_co()?;
                let ty = self.parse_ty()?;
                let l = self.parse_op(ty)?;
                self.consume(Token::Comma)?;
                let r = self.parse_op(ty)?;
                Ok(Some(ir::Is::Cmp { op: co, ty, l, r }))
            }
            Token::Alloca => {
                self.advance();
                let ty = self.parse_ty()?;
                Ok(Some(ir::Is::Alloca { ty }))
            }
            Token::Load => {
                self.advance();
                let ty = self.parse_ty()?;
                self.consume(Token::Comma)?;
                self.consume(Token::Ptr)?;
                let p = self.parse_op(ir::Ty::Ptr)?;
                Ok(Some(ir::Is::Ld { ty, p }))
            }
            Token::Store => {
                self.advance();
                let ty = self.parse_ty()?;
                let v = self.parse_op(ty)?;
                self.consume(Token::Comma)?;
                self.consume(Token::Ptr)?;
                let p = self.parse_op(ir::Ty::Ptr)?;
                Ok(Some(ir::Is::St { ty, v, p }))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ir::des;

    use super::*;

    #[test]
    fn test_op_vreg() {
        let mut deser = Deser::new("%t1");
        assert_eq!(
            deser.parse_op(ir::Ty::Ptr).unwrap(),
            ir::Op::Vreg(ir::Lid("t1"))
        );
    }

    #[test]
    fn test_op_i1() {
        let mut deser = Deser::new("1");
        assert_eq!(deser.parse_op(ir::Ty::I1).unwrap(), ir::Op::I1(true));
    }

    #[test]
    fn test_op_i8() {
        let mut deser = Deser::new("42");
        assert_eq!(deser.parse_op(ir::Ty::I8).unwrap(), ir::Op::I8(42));
    }

    #[test]
    fn test_op_i32() {
        let mut deser = Deser::new("67");
        assert_eq!(deser.parse_op(ir::Ty::I32).unwrap(), ir::Op::I32(67));
    }

    #[test]
    fn test_ty_i1() {
        let mut deser = Deser::new("i1");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::I1);
    }

    #[test]
    fn test_ty_i8() {
        let mut deser = Deser::new("i8");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::I8);
    }

    #[test]
    fn test_ty_i32() {
        let mut deser = Deser::new("i32");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::I32);
    }

    #[test]
    fn test_ty_ptr() {
        let mut deser = Deser::new("ptr");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::Ptr);
    }

    #[test]
    fn test_is_sub() {
        let mut deser = Deser::new("sub i32 %t1, 4");
        let is = deser.try_parse_is().unwrap().unwrap();
        assert_eq!(
            is,
            ir::Is::Bop {
                op: ir::Bo::Sub,
                ty: ir::Ty::I32,
                l: ir::Op::Vreg(ir::Lid("t1")),
                r: ir::Op::I32(4)
            }
        )
    }

    #[test]
    fn test_is_cmp() {
        let mut deser = Deser::new("cmp gt i32 6, 7");
        let is = deser.try_parse_is().unwrap().unwrap();
        assert_eq!(
            is,
            ir::Is::Cmp {
                op: ir::Co::Gt,
                ty: ir::Ty::I32,
                l: ir::Op::I32(6),
                r: ir::Op::I32(7)
            }
        )
    }

    #[test]
    fn test_is_alloca() {
        let mut deser = Deser::new("alloca i8");
        let is = deser.try_parse_is().unwrap().unwrap();
        assert_eq!(is, ir::Is::Alloca { ty: ir::Ty::I8 })
    }

    #[test]
    fn test_is_ld() {
        let mut deser = Deser::new("load i32, ptr %t1");
        let is = deser.try_parse_is().unwrap().unwrap();
        assert_eq!(
            is,
            ir::Is::Ld {
                ty: ir::Ty::I32,
                p: ir::Op::Vreg(ir::Lid("t1"))
            }
        )
    }

    #[test]
    fn test_is_st() {
        let mut deser = Deser::new("store i32 67, ptr %t1");
        let is = deser.try_parse_is().unwrap().unwrap();
        assert_eq!(
            is,
            ir::Is::St {
                ty: ir::Ty::I32,
                v: ir::Op::I32(67),
                p: ir::Op::Vreg(ir::Lid("t1"))
            }
        )
    }
}
