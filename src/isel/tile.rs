use crate::{ir, mir};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pat {
    Is(Box<IsPat>),
    Op(OpPat),
    Leaf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpPat {
    I1,
    I8,
    I32,
    Vreg,
    Glob,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IsPat {
    Bop {
        op_pat: ir::Bo,
        l_pat: Pat,
        r_pat: Pat,
    },
    Icmp {
        op_pat: ir::Co,
        l_pat: Pat,
        r_pat: Pat,
    },
    Alloca,
    Ld {
        p_pat: Pat,
    },
    St {
        v_pat: Pat,
        p_pat: Pat,
    },
    Ret {
        v_pat: Pat,
    },
    Jmp,
    Br {
        c_pat: Pat,
    },
    Unr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpBind {
    Match(u32),
    Const(mir::Operand),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstrBind {
    pub opcode: mir::Opcode,
    pub operands: Vec<OpBind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tile {
    pub pat: IsPat,
    pub cost: u32,
    pub binds: Vec<InstrBind>,
}
