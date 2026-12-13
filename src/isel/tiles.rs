use crate::{ir, isel::tile::*, mir};

pub fn tiles() -> Vec<Tile> {
    vec![
        Tile {
            pat: IsPat::Bop {
                bo: ir::Bo::Sub,
                l: Pat::Leaf,
                r: Pat::Leaf,
            },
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
                bo: ir::Bo::Mul,
                l: Pat::Leaf,
                r: Pat::Leaf,
            },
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
                co: ir::Co::Le,
                l: Pat::Leaf,
                r: Pat::Leaf,
            },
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
            pat: IsPat::Br { c: Pat::Leaf },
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
    ]
}
