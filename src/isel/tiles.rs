use crate::{ir, isel::tile::*, mir};

pub fn tiles() -> Vec<Tile> {
    vec![
        Tile {
            pat: IsPat::Bop {
                op_pat: ir::Bo::Sub,
                l_pat: Pat::Leaf,
                r_pat: Pat::Leaf,
            },
            cost: 4,
            binds: vec![
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Match(0), OpBind::Const(mir::Operand::Score(0))],
                },
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Match(1), OpBind::Const(mir::Operand::Score(1))],
                },
                InstrBind {
                    opcode: mir::Opcode::Ari(mir::Ari::Sub),
                    operands: vec![
                        OpBind::Const(mir::Operand::Score(0)),
                        OpBind::Const(mir::Operand::Score(1)),
                    ],
                },
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Const(mir::Operand::Score(0)), OpBind::Match(2)],
                },
            ],
        },
        Tile {
            pat: IsPat::Bop {
                op_pat: ir::Bo::Mul,
                l_pat: Pat::Leaf,
                r_pat: Pat::Leaf,
            },
            cost: 4,
            binds: vec![
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Match(0), OpBind::Const(mir::Operand::Score(0))],
                },
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Match(1), OpBind::Const(mir::Operand::Score(1))],
                },
                InstrBind {
                    opcode: mir::Opcode::Ari(mir::Ari::Mul),
                    operands: vec![
                        OpBind::Const(mir::Operand::Score(0)),
                        OpBind::Const(mir::Operand::Score(1)),
                    ],
                },
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Const(mir::Operand::Score(0)), OpBind::Match(2)],
                },
            ],
        },
        Tile {
            pat: IsPat::Icmp {
                op_pat: ir::Co::Le,
                l_pat: Pat::Leaf,
                r_pat: Pat::Leaf,
            },
            cost: 3,
            binds: vec![
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Match(0), OpBind::Const(mir::Operand::Score(0))],
                },
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![OpBind::Match(1), OpBind::Const(mir::Operand::Score(1))],
                },
                InstrBind {
                    opcode: mir::Opcode::Set(mir::Cmp::Le),
                    operands: vec![
                        OpBind::Match(2),
                        OpBind::Const(mir::Operand::Score(0)),
                        OpBind::Const(mir::Operand::Score(1)),
                    ],
                },
            ],
        },
        Tile {
            pat: IsPat::Br { c_pat: Pat::Leaf },
            cost: 2,
            binds: vec![
                InstrBind {
                    opcode: mir::Opcode::Jif,
                    operands: vec![OpBind::Match(0), OpBind::Match(1)],
                },
                InstrBind {
                    opcode: mir::Opcode::Jmp,
                    operands: vec![OpBind::Match(2)],
                },
            ],
        },
        Tile {
            pat: IsPat::Ret { v_pat: Pat::Leaf },
            cost: 2,
            binds: vec![
                InstrBind {
                    opcode: mir::Opcode::Mov,
                    operands: vec![
                        OpBind::Match(0),
                        OpBind::Const(mir::Operand::Mem(mir::Mem::Ret)),
                    ],
                },
                InstrBind {
                    opcode: mir::Opcode::Ret,
                    operands: vec![],
                },
            ],
        },
    ]
}
