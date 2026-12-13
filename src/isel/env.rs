use std::collections::HashMap;

use crate::ir;

#[derive(Debug, Clone)]
pub struct Env<'a> {
    i_table: HashMap<ir::Lid, &'a ir::Is>,
    u_table: HashMap<ir::Lid, u32>,
    b_table: HashMap<ir::Lbl, &'a ir::Bb>,
}

impl<'a> Env<'a> {
    pub fn build(fb: &'a ir::Fb) -> Self {
        let mut env = Self::new();
        env.visit_bb(None, &fb.s);
        for (lbl, bb) in fb.bs.iter() {
            env.visit_bb(Some(*lbl), bb);
        }
        env
    }

    fn new() -> Self {
        Self {
            i_table: HashMap::new(),
            u_table: HashMap::new(),
            b_table: HashMap::new(),
        }
    }

    fn visit_bb(&mut self, lbl: Option<ir::Lbl>, bb: &'a ir::Bb) {
        if let Some(lbl) = lbl {
            self.b_table.insert(lbl, bb);
        }
        for (id, i) in bb.is.iter() {
            if let Some(id) = id {
                self.i_table.insert(*id, i);
            }
            match i {
                ir::Is::Alloca { ty: _ } => (),
                ir::Is::Ld { ty: _, p: a } => {
                    self.visit_op(a);
                }
                ir::Is::Bop {
                    op: _,
                    ty: _,
                    l: a,
                    r: b,
                }
                | ir::Is::Icmp {
                    op: _,
                    ty: _,
                    l: a,
                    r: b,
                }
                | ir::Is::St { ty: _, v: a, p: b } => {
                    self.visit_op(a);
                    self.visit_op(b);
                }
                ir::Is::Cal { rt: _, f, ps } => {
                    self.visit_op(f);
                    for (_, p) in ps.iter() {
                        self.visit_op(p);
                    }
                }
                ir::Is::Phi { ty: _, vs } => {
                    for (v, _) in vs.iter() {
                        self.visit_op(v);
                    }
                }
            }
        }
        match &bb.tm {
            ir::Tm::Br { c: a, t: _, e: _ } | ir::Tm::Ret { ty: _, v: a } => {
                self.visit_op(a);
            }
            ir::Tm::Jmp { lbl: _ } | ir::Tm::Unr => (),
        }
    }

    fn visit_op(&mut self, op: &'a ir::Op) {
        match op {
            ir::Op::Vreg(lid) => {
                self.u_table
                    .entry(*lid)
                    .and_modify(|uc| *uc += 1)
                    .or_insert(1);
            }
            _ => (),
        }
    }
}
