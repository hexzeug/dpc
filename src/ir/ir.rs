#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lid(pub &'static str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gid(pub &'static str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lbl(pub &'static str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    I1,
    I8,
    I32,
    Ptr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ft {
    pub rt: Ty,
    pub ps: Vec<Ty>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    I1(bool),
    I8(i8),
    I32(i32),
    Vreg(Lid),
    Glob(Gid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bo {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Co {
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Is {
    Bop { op: Bo, ty: Ty, l: Op, r: Op },
    Icmp { op: Co, ty: Ty, l: Op, r: Op },
    Alloca { ty: Ty },
    Ld { ty: Ty, p: Op },
    St { ty: Ty, v: Op, p: Op },
    Cal { rt: Ty, f: Op, ps: Vec<(Ty, Op)> },
    Phi { ty: Ty, vs: Vec<(Op, Lbl)> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tm {
    Ret { ty: Ty, v: Op },
    Jmp { lbl: Lbl },
    Br { c: Op, t: Lbl, e: Lbl },
    Unr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bb {
    pub is: Vec<(Option<Lid>, Is)>,
    pub tm: Tm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fb {
    pub s: Bb,
    pub bs: Vec<(Lbl, Bb)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fn {
    pub ty: Ft,
    pub ps: Vec<Lid>,
    pub fb: Fb,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prog {
    pub fdefs: Vec<(Gid, Fn)>,
}
