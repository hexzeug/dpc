use crate::ir;

use super::tile::*;

impl Pat {
    pub fn matches(&self, op: &ir::Op) -> bool {
        match self {
            Pat::Is(_) => todo!("non-leaf pattern matching"),
            Pat::Op(op_pat) => match op_pat {
                OpPat::I1 => matches!(op, ir::Op::I1(_)),
                OpPat::I8 => matches!(op, ir::Op::I8(_)),
                OpPat::I32 => matches!(op, ir::Op::I32(_)),
                OpPat::Vreg => matches!(op, ir::Op::Vreg(_)),
                OpPat::Glob => matches!(op, ir::Op::Glob(_)),
            },
            Pat::Leaf => true,
        }
    }
}

impl IsPat {
    pub fn matches_is(&self, is: &ir::Is) -> bool {
        match self {
            IsPat::Bop {
                op_pat,
                l_pat,
                r_pat,
            } => {
                if let ir::Is::Bop { op, ty: _, l, r } = is {
                    op_pat == op && l_pat.matches(l) && r_pat.matches(r)
                } else {
                    false
                }
            }
            IsPat::Icmp {
                op_pat,
                l_pat,
                r_pat,
            } => {
                if let ir::Is::Icmp { op, ty: _, l, r } = is {
                    op_pat == op && l_pat.matches(l) && r_pat.matches(r)
                } else {
                    false
                }
            }
            IsPat::Alloca => matches!(is, ir::Is::Alloca { ty: _ }),
            IsPat::Ld { p_pat } => {
                if let ir::Is::Ld { ty: _, p } = is {
                    p_pat.matches(p)
                } else {
                    false
                }
            }
            IsPat::St { v_pat, p_pat } => {
                if let ir::Is::St { ty: _, v, p } = is {
                    v_pat.matches(v) && p_pat.matches(p)
                } else {
                    false
                }
            }
            IsPat::Ret { v_pat: _ } | IsPat::Jmp | IsPat::Br { c_pat: _ } | IsPat::Unr => false,
        }
    }

    pub fn matches_tm(&self, tm: &ir::Tm) -> bool {
        match self {
            IsPat::Bop {
                op_pat: _,
                l_pat: _,
                r_pat: _,
            }
            | IsPat::Icmp {
                op_pat: _,
                l_pat: _,
                r_pat: _,
            }
            | IsPat::Alloca
            | IsPat::Ld { p_pat: _ }
            | IsPat::St { v_pat: _, p_pat: _ } => false,
            IsPat::Ret { v_pat } => {
                if let ir::Tm::Ret { ty: _, v } = tm {
                    v_pat.matches(v)
                } else {
                    false
                }
            }
            IsPat::Jmp => matches!(tm, ir::Tm::Jmp { lbl: _ }),
            IsPat::Br { c_pat } => {
                if let ir::Tm::Br { c, t: _, e: _ } = tm {
                    c_pat.matches(c)
                } else {
                    false
                }
            }
            IsPat::Unr => matches!(tm, ir::Tm::Unr),
        }
    }
}
