use std::str::Chars;

use lexgen::lexer;
use lexgen_util::Loc;
use thiserror::Error;

use crate::ir::des::DeserialError::UnexpTok;

use super::ir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    // identifiers
    Lid(&'static str),
    Gid(&'static str),
    Id(&'static str),
    // literals
    IntLit(&'static str),
    // punctuation
    Comma,
    Colon,
    Lparen,
    Rparen,
    Lbrack,
    Rbrack,
    Lbrace,
    Rbrace,
    Assign,
    Eof,
    // keywords
    I1,
    I8,
    I32,
    Ptr,
    Label,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Icmp,
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
    Alloca,
    Load,
    Store,
    Call,
    Phi,
    Ret,
    Br,
    Unreachable,
    Define,
}

#[derive(Debug, Error)]
pub enum DeserialError {
    #[error("unexpected character at {}:{}", .0.line, .0.col)]
    UnexpChar(Loc),
    #[error("unexpected token '{:?}' at {}:{}", .0, .1.line, .1.col)]
    UnexpTok(Token, Loc),
    #[error("overflowing integer literal '{}' at {}:{} (expected i{})", .0, .2.line, .2.col, .1)]
    IntOverflow(&'static str, u8, Loc),
}

lexer!(
    Lexer -> Token;
    type Error = ();

    let id_char = ['a'-'z' 'A' - 'Z' '$' '.' '_' '-'];
    let id = $id_char ($id_char | ['0' - '9'])*;
    let whitespace = [' ' '\t'];
    let newline = '\r'? '\n';

    rule Init {
        $whitespace | $newline,
        $ = Token::Eof,
        "i1" = Token::I1,
        "i8" = Token::I8,
        "i32" = Token::I32,
        "ptr" = Token::Ptr,
        "label" = Token::Label,
        "add" = Token::Add,
        "sub" = Token::Sub,
        "mul" = Token::Mul,
        "div" = Token::Div,
        "mod" = Token::Mod,
        "icmp" = Token::Icmp,
        "lt" = Token::Lt,
        "le" = Token::Le,
        "eq" = Token::Eq,
        "ne" = Token::Ne,
        "ge" = Token::Ge,
        "gt" = Token::Gt,
        "alloca" = Token::Alloca,
        "load" = Token::Load,
        "store" = Token::Store,
        "call" = Token::Call,
        "phi" = Token::Phi,
        "ret" = Token::Ret,
        "br" = Token::Br,
        "unreachable" = Token::Unreachable,
        "define" = Token::Define,
        ',' = Token::Comma,
        ':' = Token::Colon,
        '(' = Token::Lparen,
        ')' = Token::Rparen,
        '[' = Token::Lbrack,
        ']' = Token::Rbrack,
        '{' = Token::Lbrace,
        '}' = Token::Rbrace,
        '=' = Token::Assign,
        '%' $id => |lexer| {
            let id: String = lexer.match_().chars().skip(1).collect();
            lexer.return_(Token::Lid(Box::leak(id.into_boxed_str())))
        },
        '@' $id => |lexer| {
            let id: String = lexer.match_().chars().skip(1).collect();
            lexer.return_(Token::Gid(Box::leak(id.into_boxed_str())))
        },
        ['0' - '9']+ => |lexer| {
            let int = lexer.match_().to_owned();
            lexer.return_(Token::IntLit(Box::leak(int.into_boxed_str())))
        },
        $id => |lexer| {
            let id: String = lexer.match_().to_owned();
            lexer.return_(Token::Id(Box::leak(id.into_boxed_str())))
        },
    }
);

pub struct Deserial<'a> {
    lexer: std::iter::Peekable<Lexer<'a, Chars<'a>>>,
}

impl<'a> Deserial<'a> {
    pub fn deserialize(input: &'a str) -> Result<ir::Pr, DeserialError> {
        let mut des = Self::new(input);
        des.parse_pr()
    }

    fn new(input: &'a str) -> Self {
        Self {
            lexer: Lexer::new(input).peekable(),
        }
    }

    fn lexeme(&mut self) -> Result<(Loc, Token, Loc), DeserialError> {
        match self.lexer.peek() {
            Some(Err(e)) => Err(DeserialError::UnexpChar(e.location)),
            Some(Ok(lexeme)) => Ok(*lexeme),
            None => panic!("consumed eof"),
        }
    }

    fn token(&mut self) -> Result<Token, DeserialError> {
        Ok(self.lexeme()?.1)
    }

    fn start_loc(&mut self) -> Result<Loc, DeserialError> {
        Ok(self.lexeme()?.0)
    }

    fn advance(&mut self) {
        self.lexer.next();
    }

    fn consume(&mut self, token: Token) -> Result<(), DeserialError> {
        if self.token()? == token {
            self.advance();
            Ok(())
        } else {
            Err(DeserialError::UnexpTok(self.token()?, self.start_loc()?))
        }
    }

    // Grammar Rules

    fn parse_lid(&mut self) -> Result<ir::Lid, DeserialError> {
        if let Token::Lid(id) = self.token()? {
            self.advance();
            Ok(ir::Lid(id))
        } else {
            Err(DeserialError::UnexpTok(self.token()?, self.start_loc()?))
        }
    }

    fn parse_gid(&mut self) -> Result<ir::Gid, DeserialError> {
        if let Token::Gid(id) = self.token()? {
            self.advance();
            Ok(ir::Gid(id))
        } else {
            Err(DeserialError::UnexpTok(self.token()?, self.start_loc()?))
        }
    }

    fn parse_op(&mut self, ty: &ir::Ty) -> Result<ir::Op, DeserialError> {
        match self.token()? {
            Token::Lid(_) => Ok(ir::Op::Vreg(self.parse_lid()?)),
            Token::Gid(_) => Ok(ir::Op::Glob(self.parse_gid()?)),
            Token::IntLit(s) => {
                self.advance();
                match ty {
                    ir::Ty::I1 => match s {
                        "0" => Ok(ir::Op::I1(false)),
                        "1" => Ok(ir::Op::I1(true)),
                        _ => Err(DeserialError::IntOverflow(s, 1, self.start_loc()?)),
                    },
                    ir::Ty::I8 => match s.parse() {
                        Ok(i) => Ok(ir::Op::I8(i)),
                        Err(_) => Err(DeserialError::IntOverflow(s, 8, self.start_loc()?)),
                    },
                    ir::Ty::I32 => match s.parse() {
                        Ok(i) => Ok(ir::Op::I32(i)),
                        Err(_) => Err(DeserialError::IntOverflow(s, 32, self.start_loc()?)),
                    },
                    ir::Ty::Ptr => {
                        Err(DeserialError::UnexpTok(Token::IntLit(s), self.start_loc()?))
                    }
                }
            }
            t => Err(DeserialError::UnexpTok(t, self.start_loc()?)),
        }
    }

    fn parse_ty(&mut self) -> Result<ir::Ty, DeserialError> {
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
            t => Err(DeserialError::UnexpTok(t, self.start_loc()?)),
        }
    }

    fn parse_bop(&mut self, bo: ir::Bo) -> Result<ir::Is, DeserialError> {
        let ty = self.parse_ty()?;
        let l = self.parse_op(&ty)?;
        self.consume(Token::Comma)?;
        let r = self.parse_op(&ty)?;
        Ok(ir::Is::Bop { op: bo, ty, l, r })
    }

    fn parse_co(&mut self) -> Result<ir::Co, DeserialError> {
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
            t => Err(UnexpTok(t, self.start_loc()?)),
        }
    }

    fn parse_lbl(&mut self) -> Result<ir::Lbl, DeserialError> {
        match self.token()? {
            Token::Lid(id) => {
                self.advance();
                Ok(ir::Lbl(id))
            }
            t => Err(DeserialError::UnexpTok(t, self.start_loc()?)),
        }
    }

    fn parse_is(&mut self) -> Result<ir::Is, DeserialError> {
        match self.token()? {
            Token::Add => {
                self.advance();
                Ok(self.parse_bop(ir::Bo::Add)?)
            }
            Token::Sub => {
                self.advance();
                Ok(self.parse_bop(ir::Bo::Sub)?)
            }
            Token::Mul => {
                self.advance();
                Ok(self.parse_bop(ir::Bo::Mul)?)
            }
            Token::Div => {
                self.advance();
                Ok(self.parse_bop(ir::Bo::Div)?)
            }
            Token::Mod => {
                self.advance();
                Ok(self.parse_bop(ir::Bo::Mod)?)
            }
            Token::Icmp => {
                self.advance();
                let co = self.parse_co()?;
                let ty = self.parse_ty()?;
                let l = self.parse_op(&ty)?;
                self.consume(Token::Comma)?;
                let r = self.parse_op(&ty)?;
                Ok(ir::Is::Icmp { op: co, ty, l, r })
            }
            Token::Alloca => {
                self.advance();
                let ty = self.parse_ty()?;
                Ok(ir::Is::Alloca { ty })
            }
            Token::Load => {
                self.advance();
                let ty = self.parse_ty()?;
                self.consume(Token::Comma)?;
                self.consume(Token::Ptr)?;
                let p = self.parse_op(&ir::Ty::Ptr)?;
                Ok(ir::Is::Ld { ty, p })
            }
            Token::Store => {
                self.advance();
                let ty = self.parse_ty()?;
                let v = self.parse_op(&ty)?;
                self.consume(Token::Comma)?;
                self.consume(Token::Ptr)?;
                let p = self.parse_op(&ir::Ty::Ptr)?;
                Ok(ir::Is::St { ty, v, p })
            }
            Token::Call => {
                self.advance();
                let rt = self.parse_ty()?;
                let f = self.parse_op(&ir::Ty::Ptr)?;
                self.consume(Token::Lparen)?;
                let mut ps = Vec::new();
                if self.token()? != Token::Rparen {
                    loop {
                        let ty = self.parse_ty()?;
                        let p = self.parse_op(&ty)?;
                        ps.push((ty, p));
                        if self.token()? == Token::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.consume(Token::Rparen)?;
                Ok(ir::Is::Cal { rt, f, ps })
            }
            Token::Phi => {
                self.advance();
                let ty = self.parse_ty()?;
                let mut vs = Vec::new();
                loop {
                    self.consume(Token::Lbrack)?;
                    let v = self.parse_op(&ty)?;
                    self.consume(Token::Comma)?;
                    let lbl = self.parse_lbl()?;
                    self.consume(Token::Rbrack)?;
                    vs.push((v, lbl));
                    if self.token()? == Token::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                Ok(ir::Is::Phi { ty, vs })
            }
            t => Err(DeserialError::UnexpTok(t, self.start_loc()?)),
        }
    }

    fn parse_tm(&mut self) -> Result<ir::Tm, DeserialError> {
        match self.token()? {
            Token::Ret => {
                self.advance();
                let ty = self.parse_ty()?;
                let v = self.parse_op(&ty)?;
                Ok(ir::Tm::Ret { ty, v })
            }
            Token::Br => {
                self.advance();
                match self.token()? {
                    Token::Label => {
                        self.advance();
                        let lbl = self.parse_lbl()?;
                        Ok(ir::Tm::Jmp { lbl })
                    }
                    Token::I1 => {
                        self.advance();
                        let c = self.parse_op(&ir::Ty::I1)?;
                        self.consume(Token::Comma)?;
                        self.consume(Token::Label)?;
                        let t = self.parse_lbl()?;
                        self.consume(Token::Comma)?;
                        self.consume(Token::Label)?;
                        let e = self.parse_lbl()?;
                        Ok(ir::Tm::Br { c, t, e })
                    }
                    t => Err(DeserialError::UnexpTok(t, self.start_loc()?)),
                }
            }
            Token::Unreachable => {
                self.advance();
                Ok(ir::Tm::Unr)
            }
            t => Err(DeserialError::UnexpTok(t, self.start_loc()?)),
        }
    }

    fn parse_bb(&mut self) -> Result<ir::Bb, DeserialError> {
        let mut is = Vec::new();
        loop {
            match self.token()? {
                Token::Lid(_) => {
                    let lid = self.parse_lid()?;
                    self.consume(Token::Assign)?;
                    let i = self.parse_is()?;
                    is.push((Some(lid), i));
                }
                Token::Add
                | Token::Sub
                | Token::Mul
                | Token::Div
                | Token::Mod
                | Token::Icmp
                | Token::Alloca
                | Token::Load
                | Token::Store
                | Token::Call
                | Token::Phi => {
                    let i = self.parse_is()?;
                    is.push((None, i));
                }
                _ => break,
            }
        }
        let tm = self.parse_tm()?;
        Ok(ir::Bb { is, tm })
    }

    fn parse_fb(&mut self) -> Result<ir::Fb, DeserialError> {
        self.consume(Token::Lbrace)?;
        let s = self.parse_bb()?;
        let mut bs = Vec::new();
        while let Token::Id(id) = self.token()? {
            self.advance();
            self.consume(Token::Colon)?;
            let bb = self.parse_bb()?;
            bs.push((ir::Lbl(id), bb));
        }
        self.consume(Token::Rbrace)?;
        Ok(ir::Fb { s, bs })
    }

    fn parse_fn(&mut self) -> Result<(ir::Gid, ir::Fn), DeserialError> {
        self.consume(Token::Define)?;
        let rt = self.parse_ty()?;
        let n = self.parse_gid()?;
        self.consume(Token::Lparen)?;
        let mut ts = Vec::new();
        let mut ps = Vec::new();
        if self.token()? != Token::Rparen {
            loop {
                let ty = self.parse_ty()?;
                let p = self.parse_lid()?;
                ts.push(ty);
                ps.push(p);
                if self.token()? == Token::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.consume(Token::Rparen)?;
        let fb = self.parse_fb()?;
        Ok((
            n,
            ir::Fn {
                ty: ir::Ft { rt, ps: ts },
                ps,
                fb,
            },
        ))
    }

    fn parse_pr(&mut self) -> Result<ir::Pr, DeserialError> {
        let mut fdefs = Vec::new();
        loop {
            match self.token()? {
                Token::Define => fdefs.push(self.parse_fn()?),
                _ => break,
            }
        }
        self.consume(Token::Eof)?;
        Ok(ir::Pr { fdefs })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_op_vreg() {
        let mut deser = Deserial::new("%t1");
        assert_eq!(
            deser.parse_op(&ir::Ty::Ptr).unwrap(),
            ir::Op::Vreg(ir::Lid("t1"))
        );
    }

    #[test]
    fn test_op_glob() {
        let mut deser = Deserial::new("@t1");
        assert_eq!(
            deser.parse_op(&ir::Ty::Ptr).unwrap(),
            ir::Op::Glob(ir::Gid("t1"))
        );
    }

    #[test]
    fn test_op_i1() {
        let mut deser = Deserial::new("1");
        assert_eq!(deser.parse_op(&ir::Ty::I1).unwrap(), ir::Op::I1(true));
    }

    #[test]
    fn test_op_i8() {
        let mut deser = Deserial::new("42");
        assert_eq!(deser.parse_op(&ir::Ty::I8).unwrap(), ir::Op::I8(42));
    }

    #[test]
    fn test_op_i32() {
        let mut deser = Deserial::new("67");
        assert_eq!(deser.parse_op(&ir::Ty::I32).unwrap(), ir::Op::I32(67));
    }

    #[test]
    fn test_ty_i1() {
        let mut deser = Deserial::new("i1");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::I1);
    }

    #[test]
    fn test_ty_i8() {
        let mut deser = Deserial::new("i8");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::I8);
    }

    #[test]
    fn test_ty_i32() {
        let mut deser = Deserial::new("i32");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::I32);
    }

    #[test]
    fn test_ty_ptr() {
        let mut deser = Deserial::new("ptr");
        assert_eq!(deser.parse_ty().unwrap(), ir::Ty::Ptr);
    }

    #[test]
    fn test_is_sub() {
        let mut deser = Deserial::new("sub i32 %t1, 4");
        let is = deser.parse_is().unwrap();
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
    fn test_is_icmp() {
        let mut deser = Deserial::new("icmp gt i32 6, 7");
        let is = deser.parse_is().unwrap();
        assert_eq!(
            is,
            ir::Is::Icmp {
                op: ir::Co::Gt,
                ty: ir::Ty::I32,
                l: ir::Op::I32(6),
                r: ir::Op::I32(7)
            }
        )
    }

    #[test]
    fn test_is_alloca() {
        let mut deser = Deserial::new("alloca i8");
        let is = deser.parse_is().unwrap();
        assert_eq!(is, ir::Is::Alloca { ty: ir::Ty::I8 })
    }

    #[test]
    fn test_is_ld() {
        let mut deser = Deserial::new("load i32, ptr %t1");
        let is = deser.parse_is().unwrap();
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
        let mut deser = Deserial::new("store i32 67, ptr %t1");
        let is = deser.parse_is().unwrap();
        assert_eq!(
            is,
            ir::Is::St {
                ty: ir::Ty::I32,
                v: ir::Op::I32(67),
                p: ir::Op::Vreg(ir::Lid("t1"))
            }
        )
    }

    #[test]
    fn test_is_call() {
        let mut deser = Deserial::new("call i32 @foo(i8 3, i1 0, ptr %t1)");
        let is = deser.parse_is().unwrap();
        assert_eq!(
            is,
            ir::Is::Cal {
                rt: ir::Ty::I32,
                f: ir::Op::Glob(ir::Gid("foo")),
                ps: vec![
                    (ir::Ty::I8, ir::Op::I8(3)),
                    (ir::Ty::I1, ir::Op::I1(false)),
                    (ir::Ty::Ptr, ir::Op::Vreg(ir::Lid("t1")))
                ]
            }
        )
    }

    #[test]
    fn test_is_phi() {
        let mut deser = Deserial::new("phi i8 [3, %label1], [0, %label2]");
        let is = deser.parse_is().unwrap();
        assert_eq!(
            is,
            ir::Is::Phi {
                ty: ir::Ty::I8,
                vs: vec![
                    (ir::Op::I8(3), ir::Lbl("label1")),
                    (ir::Op::I8(0), ir::Lbl("label2"))
                ]
            }
        )
    }

    #[test]
    fn test_tm_ret() {
        let mut deser = Deserial::new("ret i32 0");
        let tm = deser.parse_tm().unwrap();
        assert_eq!(
            tm,
            ir::Tm::Ret {
                ty: ir::Ty::I32,
                v: ir::Op::I32(0)
            }
        )
    }

    #[test]
    fn test_tm_jmp() {
        let mut deser = Deserial::new("br label %next");
        let tm = deser.parse_tm().unwrap();
        assert_eq!(
            tm,
            ir::Tm::Jmp {
                lbl: ir::Lbl("next"),
            }
        )
    }

    #[test]
    fn test_tm_br() {
        let mut deser = Deserial::new("br i1 %cond, label %then, label %else");
        let tm = deser.parse_tm().unwrap();
        assert_eq!(
            tm,
            ir::Tm::Br {
                c: ir::Op::Vreg(ir::Lid("cond")),
                t: ir::Lbl("then"),
                e: ir::Lbl("else")
            }
        )
    }

    #[test]
    fn test_tm_unr() {
        let mut deser = Deserial::new("unreachable");
        let tm = deser.parse_tm().unwrap();
        assert_eq!(tm, ir::Tm::Unr)
    }

    #[test]
    fn test_bb() {
        let mut deser = Deserial::new(
            "
%x = alloca i8
store i8 0, ptr %x
br label %next
            ",
        );
        let bb = deser.parse_bb().unwrap();
        assert_eq!(
            bb,
            ir::Bb {
                is: vec![
                    (Some(ir::Lid("x")), ir::Is::Alloca { ty: ir::Ty::I8 }),
                    (
                        None,
                        ir::Is::St {
                            ty: ir::Ty::I8,
                            v: ir::Op::I8(0),
                            p: ir::Op::Vreg(ir::Lid("x"))
                        }
                    )
                ],
                tm: ir::Tm::Jmp {
                    lbl: ir::Lbl("next")
                }
            }
        )
    }

    #[test]
    fn test_fb() {
        let mut deser = Deserial::new(
            "
{
  br i1 %arg1, label %then, label %else
then:
  ret i8 1
else:
  ret i8 0
}
            ",
        );
        let fb = deser.parse_fb().unwrap();
        assert_eq!(
            fb,
            ir::Fb {
                s: ir::Bb {
                    is: vec![],
                    tm: ir::Tm::Br {
                        c: ir::Op::Vreg(ir::Lid("arg1")),
                        t: ir::Lbl("then"),
                        e: ir::Lbl("else")
                    }
                },
                bs: vec![
                    (
                        ir::Lbl("then"),
                        ir::Bb {
                            is: vec![],
                            tm: ir::Tm::Ret {
                                ty: ir::Ty::I8,
                                v: ir::Op::I8(1)
                            }
                        }
                    ),
                    (
                        ir::Lbl("else"),
                        ir::Bb {
                            is: vec![],
                            tm: ir::Tm::Ret {
                                ty: ir::Ty::I8,
                                v: ir::Op::I8(0)
                            }
                        }
                    )
                ]
            }
        )
    }

    #[test]
    fn test_fn() {
        let mut des = Deserial::new(
            "
define i32 @add(i32 %a, i32 %b) {
  %r = add i32 %a, %b
  ret i32 %r
}
            ",
        );
        let (gid, f) = des.parse_fn().unwrap();
        assert_eq!(gid, ir::Gid("add"));
        assert_eq!(
            f,
            ir::Fn {
                ty: ir::Ft {
                    rt: ir::Ty::I32,
                    ps: vec![ir::Ty::I32, ir::Ty::I32]
                },
                ps: vec![ir::Lid("a"), ir::Lid("b")],
                fb: ir::Fb {
                    s: ir::Bb {
                        is: vec![(
                            Some(ir::Lid("r")),
                            ir::Is::Bop {
                                op: ir::Bo::Add,
                                ty: ir::Ty::I32,
                                l: ir::Op::Vreg(ir::Lid("a")),
                                r: ir::Op::Vreg(ir::Lid("b"))
                            }
                        )],
                        tm: ir::Tm::Ret {
                            ty: ir::Ty::I32,
                            v: ir::Op::Vreg(ir::Lid("r"))
                        }
                    },
                    bs: vec![]
                }
            }
        )
    }

    #[test]
    fn test_pr() {
        let mut des = Deserial::new(
            "
define i1 @a() {
  unreachable
}
define i1 @b() {
  unreachable
}
            ",
        );
        let f = ir::Fn {
            ty: ir::Ft {
                rt: ir::Ty::I1,
                ps: vec![],
            },
            ps: vec![],
            fb: ir::Fb {
                s: ir::Bb {
                    is: vec![],
                    tm: ir::Tm::Unr,
                },
                bs: vec![],
            },
        };
        let pr = des.parse_pr().unwrap();
        assert_eq!(
            pr,
            ir::Pr {
                fdefs: vec![(ir::Gid("a"), f.clone()), (ir::Gid("b"), f)]
            }
        )
    }
}
