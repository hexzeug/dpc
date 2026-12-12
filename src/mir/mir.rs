#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ari {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Mov,
    Ari(Ari),
    Set(Cmp),
    Jif,
    Jmp,
    Enter,
    Call,
    Receive,
    Leave,
    Ret,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Imm {
    I1(bool),
    I8(i8),
    I32(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mem {
    Alloca(&'static str),
    Spill(u32),
    Param(u32),
    CallSiteFrame { id: u32, idx: Option<u32> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Imm(Imm),
    Vreg(&'static str),
    Score(u32),
    Mem(Mem),
    Label(&'static str),
    CallSiteId(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    pub opcode: Opcode,
    pub operands: Vec<Operand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub instrs: Vec<Instr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progr {
    pub blocks: Vec<(&'static str, Block)>,
}
