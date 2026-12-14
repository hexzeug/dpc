#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opc {
    Param,
    Label,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Ilt,
    Ile,
    Ieq,
    Ine,
    Ige,
    Igt,
    Alloca,
    Ld,
    St,
    Cal,
    Phi,
    Ret,
    Jmp,
    Br,
    Unr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typ {
    I1,
    I8,
    I32,
    Ptr,
    Lbl,
    Fun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Val {
    Int(i64),
    Lcl(u32),
    Gbl(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opr {
    pub typ: Typ,
    pub val: Val,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ins {
    pub opc: Opc,
    pub typ: Option<Typ>,
    pub oprs: Vec<Opr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fun {
    pub ret: Typ,
    pub inss: Vec<Ins>,
    pub symmap: Vec<Option<&'static str>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prg {
    pub funs: Vec<Fun>,
    pub symmap: Vec<Option<&'static str>>,
}
