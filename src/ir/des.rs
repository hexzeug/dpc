use std::str::Chars;

use lexgen::lexer;
use lexgen_util::Loc;
use thiserror::Error;

use super::ir;

#[derive(Debug)]
enum Token {
    Uid(&'static str),
    IntLit(&'static str),
    I1,
    I8,
    I32,
    Ptr,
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
    lexer: Lexer<'a, Chars<'a>>,
    loc: Loc,
}

impl<'a> Deser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            lexer: Lexer::new(input),
            loc: Default::default(),
        }
    }

    fn next_token(&mut self) -> Result<Token, DeserError> {
        match self.lexer.next() {
            None => Err(DeserError::Eof),
            Some(Err(e)) => Err(DeserError::LexingError(e.location)),
            Some(Ok((loc, t, _))) => {
                self.loc = loc;
                Ok(t)
            }
        }
    }

    fn parse_op(&mut self, ty: ir::Ty) -> Result<ir::Op, DeserError> {
        match self.next_token()? {
            Token::Uid(uid) => Ok(ir::Op::Vreg(ir::Uid(uid))),
            Token::IntLit(s) => match ty {
                ir::Ty::I1 => match s {
                    "0" => Ok(ir::Op::I1(false)),
                    "1" => Ok(ir::Op::I1(true)),
                    _ => Err(DeserError::IntOverflow(s, 1, self.loc)),
                },
                ir::Ty::I8 => match s.parse() {
                    Ok(i) => Ok(ir::Op::I8(i)),
                    Err(_) => Err(DeserError::IntOverflow(s, 8, self.loc)),
                },
                ir::Ty::I32 => match s.parse() {
                    Ok(i) => Ok(ir::Op::I32(i)),
                    Err(_) => Err(DeserError::IntOverflow(s, 32, self.loc)),
                },
                ir::Ty::Ptr => Err(DeserError::ParsingError(Token::IntLit(s), self.loc)),
            },
            t => Err(DeserError::ParsingError(t, self.loc)),
        }
    }

    fn parse_ty(&mut self) -> Result<ir::Ty, DeserError> {
        match self.next_token()? {
            Token::I1 => Ok(ir::Ty::I1),
            Token::I8 => Ok(ir::Ty::I8),
            Token::I32 => Ok(ir::Ty::I32),
            Token::Ptr => Ok(ir::Ty::Ptr),
            t => Err(DeserError::ParsingError(t, self.loc)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_op_vreg() {
        let mut deser = Deser::new("%t1");
        assert_eq!(
            deser.parse_op(ir::Ty::Ptr).unwrap(),
            ir::Op::Vreg(ir::Uid("t1"))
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
}
