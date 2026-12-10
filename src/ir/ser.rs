use std::fmt::Write;

use super::ir::*;

pub struct Serial {
    buf: String,
    indent: u8,
}

impl Serial {
    pub fn serialize(pr: &Pr) -> String {
        let mut ser = Self::new();
        ser.write_pr(pr);
        ser.buf
    }

    fn new() -> Self {
        Self {
            buf: String::new(),
            indent: 0,
        }
    }

    fn indent(&mut self) {
        self.indent = self.indent.saturating_add(1);
    }

    fn unindent(&mut self) {
        self.indent = self.indent.saturating_sub(1);
    }

    fn write_newline(&mut self) {
        write!(self.buf, "\n").unwrap();
        for _ in 0..self.indent {
            write!(self.buf, "  ").unwrap();
        }
    }

    fn write_lid(&mut self, lid: Lid) {
        write!(self.buf, "%{}", lid.0).unwrap();
    }

    fn write_gid(&mut self, gid: Gid) {
        write!(self.buf, "@{}", gid.0).unwrap();
    }

    fn write_lbl(&mut self, lbl: Lbl) {
        write!(self.buf, "%{}", lbl.0).unwrap();
    }

    fn write_op(&mut self, op: &Op) {
        match op {
            Op::I1(b) => {
                if *b {
                    write!(self.buf, "1").unwrap();
                } else {
                    write!(self.buf, "0").unwrap();
                }
            }
            Op::I8(i) => write!(self.buf, "{}", i).unwrap(),
            Op::I32(i) => write!(self.buf, "{}", i).unwrap(),
            Op::Vreg(lid) => self.write_lid(*lid),
            Op::Glob(gid) => self.write_gid(*gid),
        }
    }

    fn write_ty(&mut self, ty: &Ty) {
        match ty {
            Ty::I1 => write!(self.buf, "i1").unwrap(),
            Ty::I8 => write!(self.buf, "i8").unwrap(),
            Ty::I32 => write!(self.buf, "i32").unwrap(),
            Ty::Ptr => write!(self.buf, "ptr").unwrap(),
        }
    }

    fn write_bo(&mut self, bo: &Bo) {
        match bo {
            Bo::Add => write!(self.buf, "add").unwrap(),
            Bo::Sub => write!(self.buf, "sub").unwrap(),
            Bo::Mul => write!(self.buf, "mul").unwrap(),
            Bo::Div => write!(self.buf, "div").unwrap(),
            Bo::Mod => write!(self.buf, "mod").unwrap(),
        }
    }

    fn write_co(&mut self, co: &Co) {
        match co {
            Co::Lt => write!(self.buf, "lt").unwrap(),
            Co::Le => write!(self.buf, "le").unwrap(),
            Co::Eq => write!(self.buf, "eq").unwrap(),
            Co::Ne => write!(self.buf, "ne").unwrap(),
            Co::Ge => write!(self.buf, "ge").unwrap(),
            Co::Gt => write!(self.buf, "gt").unwrap(),
        }
    }

    fn write_is(&mut self, is: &Is) {
        match is {
            Is::Bop { op, ty, l, r } => {
                self.write_bo(op);
                write!(self.buf, " ").unwrap();
                self.write_ty(ty);
                write!(self.buf, " ").unwrap();
                self.write_op(l);
                write!(self.buf, ", ").unwrap();
                self.write_op(r);
            }
            Is::Icmp { op, ty, l, r } => {
                write!(self.buf, "icmp ").unwrap();
                self.write_co(op);
                write!(self.buf, " ").unwrap();
                self.write_ty(ty);
                write!(self.buf, " ").unwrap();
                self.write_op(l);
                write!(self.buf, ", ").unwrap();
                self.write_op(r);
            }
            Is::Alloca { ty } => {
                write!(self.buf, "alloca ").unwrap();
                self.write_ty(ty);
            }
            Is::Ld { ty, p } => {
                write!(self.buf, "load ").unwrap();
                self.write_ty(ty);
                write!(self.buf, ", ptr ").unwrap();
                self.write_op(p);
            }
            Is::St { ty, v, p } => {
                write!(self.buf, "store ").unwrap();
                self.write_ty(ty);
                write!(self.buf, " ").unwrap();
                self.write_op(v);
                write!(self.buf, ", ptr ").unwrap();
                self.write_op(p);
            }
            Is::Cal { rt, f, ps } => {
                write!(self.buf, "call ").unwrap();
                self.write_ty(rt);
                write!(self.buf, " ").unwrap();
                self.write_op(f);
                write!(self.buf, "(").unwrap();
                for (i, (ty, p)) in ps.iter().enumerate() {
                    if i != 0 {
                        write!(self.buf, ", ").unwrap();
                    };
                    self.write_ty(ty);
                    write!(self.buf, " ").unwrap();
                    self.write_op(p);
                }
                write!(self.buf, ")").unwrap();
            }
            Is::Phi { ty, vs } => {
                write!(self.buf, "phi ").unwrap();
                self.write_ty(ty);
                write!(self.buf, " ").unwrap();
                for (i, (op, lbl)) in vs.iter().enumerate() {
                    if i != 0 {
                        write!(self.buf, ", ").unwrap();
                    }
                    write!(self.buf, "[").unwrap();
                    self.write_op(op);
                    write!(self.buf, ", ").unwrap();
                    self.write_lbl(*lbl);
                    write!(self.buf, "]").unwrap();
                }
            }
        }
    }

    fn write_tm(&mut self, tm: &Tm) {
        match tm {
            Tm::Ret { ty, v } => {
                write!(self.buf, "ret ").unwrap();
                self.write_ty(ty);
                write!(self.buf, " ").unwrap();
                self.write_op(v);
            }
            Tm::Jmp { lbl } => {
                write!(self.buf, "br label ").unwrap();
                self.write_lbl(*lbl);
            }
            Tm::Br { c, t, e } => {
                write!(self.buf, "br i1 ").unwrap();
                self.write_op(c);
                write!(self.buf, ", label ").unwrap();
                self.write_lbl(*t);
                write!(self.buf, ", label ").unwrap();
                self.write_lbl(*e);
            }
            Tm::Unr => {
                write!(self.buf, "unreachable").unwrap();
            }
        }
    }

    fn write_bb(&mut self, bb: &Bb) {
        for (vreg, is) in bb.is.iter() {
            if let Some(vreg) = vreg {
                self.write_lid(*vreg);
                write!(self.buf, " = ").unwrap();
            }
            self.write_is(is);
            self.write_newline();
        }
        self.write_tm(&bb.tm);
    }

    fn write_fb(&mut self, fb: &Fb) {
        write!(self.buf, "{{").unwrap();
        self.indent();
        self.write_newline();
        self.write_bb(&fb.s);
        self.unindent();
        self.write_newline();
        for (lbl, bb) in fb.bs.iter() {
            write!(self.buf, "{}:", lbl.0).unwrap();
            self.indent();
            self.write_newline();
            self.write_bb(bb);
            self.unindent();
            self.write_newline();
        }
        write!(self.buf, "}}").unwrap();
    }

    fn write_fn(&mut self, n: Gid, f: &Fn) {
        write!(self.buf, "define ").unwrap();
        self.write_ty(&f.ty.rt);
        write!(self.buf, " ").unwrap();
        self.write_gid(n);
        write!(self.buf, "(").unwrap();
        for (i, (t, p)) in f.ty.ps.iter().zip(f.ps.iter()).enumerate() {
            if i != 0 {
                write!(self.buf, ", ").unwrap();
            }
            self.write_ty(t);
            write!(self.buf, " ").unwrap();
            self.write_lid(*p);
        }
        write!(self.buf, ") ").unwrap();
        self.write_fb(&f.fb);
    }

    fn write_pr(&mut self, pr: &Pr) {
        for (i, (n, f)) in pr.fdefs.iter().enumerate() {
            if i != 0 {
                self.write_newline();
                self.write_newline();
            }
            self.write_fn(*n, f);
        }
        self.write_newline();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_op_i1() {
        let mut ser = Serial::new();
        ser.write_op(&Op::I1(true));
        assert_eq!(ser.buf, "1");
    }

    #[test]
    fn test_op_i8() {
        let mut ser = Serial::new();
        ser.write_op(&Op::I8(42));
        assert_eq!(ser.buf, "42");
    }

    #[test]
    fn test_op_i32() {
        let mut ser = Serial::new();
        ser.write_op(&Op::I32(67));
        assert_eq!(ser.buf, "67");
    }

    #[test]
    fn test_op_vreg() {
        let mut ser = Serial::new();
        ser.write_op(&Op::Vreg(Lid("t1")));
        assert_eq!(ser.buf, "%t1");
    }

    #[test]
    fn test_op_glob() {
        let mut ser = Serial::new();
        ser.write_op(&Op::Glob(Gid("t1")));
        assert_eq!(ser.buf, "@t1");
    }

    #[test]
    fn test_ty_i1() {
        let mut ser = Serial::new();
        ser.write_ty(&Ty::I1);
        assert_eq!(ser.buf, "i1");
    }

    #[test]
    fn test_ty_i8() {
        let mut ser = Serial::new();
        ser.write_ty(&Ty::I8);
        assert_eq!(ser.buf, "i8");
    }

    #[test]
    fn test_ty_i32() {
        let mut ser = Serial::new();
        ser.write_ty(&Ty::I32);
        assert_eq!(ser.buf, "i32");
    }

    #[test]
    fn test_ty_ptr() {
        let mut ser = Serial::new();
        ser.write_ty(&Ty::Ptr);
        assert_eq!(ser.buf, "ptr");
    }

    #[test]
    fn test_is_bop() {
        let mut ser = Serial::new();
        ser.write_is(&Is::Bop {
            op: Bo::Add,
            ty: Ty::I32,
            l: Op::Vreg(Lid("t1")),
            r: Op::I32(4),
        });
        assert_eq!(ser.buf, "add i32 %t1, 4");
    }

    #[test]
    fn test_is_icmp() {
        let mut ser = Serial::new();
        ser.write_is(&Is::Icmp {
            op: Co::Eq,
            ty: Ty::I32,
            l: Op::I32(0),
            r: Op::I32(1),
        });
        assert_eq!(ser.buf, "icmp eq i32 0, 1")
    }

    #[test]
    fn test_is_alloca() {
        let mut ser = Serial::new();
        ser.write_is(&Is::Alloca { ty: Ty::I32 });
        assert_eq!(ser.buf, "alloca i32");
    }

    #[test]
    fn test_is_ld() {
        let mut ser = Serial::new();
        ser.write_is(&Is::Ld {
            ty: Ty::I32,
            p: Op::Vreg(Lid("t1")),
        });
        assert_eq!(ser.buf, "load i32, ptr %t1")
    }

    #[test]
    fn test_is_st() {
        let mut ser = Serial::new();
        ser.write_is(&Is::St {
            ty: Ty::I8,
            v: Op::I8(4),
            p: Op::Vreg(Lid("t1")),
        });
        assert_eq!(ser.buf, "store i8 4, ptr %t1")
    }

    #[test]
    fn test_is_call() {
        let mut ser = Serial::new();
        ser.write_is(&Is::Cal {
            rt: Ty::I8,
            f: Op::Glob(Gid("foo")),
            ps: vec![(Ty::I32, Op::I32(10)), (Ty::I1, Op::I1(true))],
        });
        assert_eq!(ser.buf, "call i8 @foo(i32 10, i1 1)")
    }

    #[test]
    fn test_is_phi() {
        let mut ser = Serial::new();
        ser.write_is(&Is::Phi {
            ty: Ty::I32,
            vs: vec![
                (Op::I32(2), Lbl("label1")),
                (Op::Vreg(Lid("t1")), Lbl("label2")),
            ],
        });
        assert_eq!(ser.buf, "phi i32 [2, %label1], [%t1, %label2]")
    }

    #[test]
    fn test_tm_ret() {
        let mut ser = Serial::new();
        ser.write_tm(&Tm::Ret {
            ty: Ty::I8,
            v: Op::I8(3),
        });
        assert_eq!(ser.buf, "ret i8 3")
    }

    #[test]
    fn test_tm_jmp() {
        let mut ser = Serial::new();
        ser.write_tm(&Tm::Jmp { lbl: Lbl("next") });
        assert_eq!(ser.buf, "br label %next")
    }

    #[test]
    fn test_tm_br() {
        let mut ser = Serial::new();
        ser.write_tm(&Tm::Br {
            c: Op::I1(true),
            t: Lbl("then"),
            e: Lbl("else"),
        });
        assert_eq!(ser.buf, "br i1 1, label %then, label %else")
    }

    #[test]
    fn test_tm_unr() {
        let mut ser = Serial::new();
        ser.write_tm(&Tm::Unr);
        assert_eq!(ser.buf, "unreachable")
    }

    #[test]
    fn test_bb() {
        let mut ser = Serial::new();
        ser.indent();
        ser.write_bb(&Bb {
            is: vec![
                (Some(Lid("x")), Is::Alloca { ty: Ty::I32 }),
                (
                    None,
                    Is::Cal {
                        rt: Ty::I32,
                        f: Op::Glob(Gid("exit")),
                        ps: vec![(Ty::I32, Op::Vreg(Lid("x")))],
                    },
                ),
            ],
            tm: Tm::Unr,
        });
        assert_eq!(
            ser.buf,
            "%x = alloca i32
  call i32 @exit(i32 %x)
  unreachable"
        );
    }

    #[test]
    fn test_fb() {
        let mut ser = Serial::new();
        let bb = Bb {
            is: vec![(
                None,
                Is::St {
                    ty: Ty::I8,
                    v: Op::I8(0),
                    p: Op::Vreg(Lid("arg1")),
                },
            )],
            tm: Tm::Jmp { lbl: Lbl("hang") },
        };
        ser.write_fb(&Fb {
            s: bb.clone(),
            bs: vec![(Lbl("hang"), bb)],
        });
        assert_eq!(
            ser.buf,
            "{
  store i8 0, ptr %arg1
  br label %hang
hang:
  store i8 0, ptr %arg1
  br label %hang
}"
        )
    }

    #[test]
    fn test_fn() {
        let mut ser = Serial::new();
        ser.write_fn(
            Gid("foo"),
            &Fn {
                ty: Ft {
                    rt: Ty::I32,
                    ps: vec![Ty::I32, Ty::I1],
                },
                ps: vec![Lid("arg1"), Lid("arg2")],
                fb: Fb {
                    s: Bb {
                        is: vec![],
                        tm: Tm::Unr,
                    },
                    bs: vec![],
                },
            },
        );
        assert_eq!(
            ser.buf,
            "define i32 @foo(i32 %arg1, i1 %arg2) {
  unreachable
}"
        )
    }

    #[test]
    fn test_pr() {
        let mut ser = Serial::new();
        let f = Fn {
            ty: Ft {
                rt: Ty::I1,
                ps: vec![],
            },
            ps: vec![],
            fb: Fb {
                s: Bb {
                    is: vec![],
                    tm: Tm::Unr,
                },
                bs: vec![],
            },
        };
        ser.write_pr(&Pr {
            fdefs: vec![(Gid("foo"), f.clone()), (Gid("bar"), f)],
        });
        assert_eq!(
            ser.buf,
            "define i1 @foo() {
  unreachable
}

define i1 @bar() {
  unreachable
}
"
        );
    }
}
