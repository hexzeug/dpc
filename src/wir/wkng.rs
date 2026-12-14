use crate::{ir, symtbl::SymTbl, wir::wir};

pub fn weaken(pr: &ir::Pr) -> wir::Prg {
    weaken_pr(pr)
}

fn weaken_ty(ty: &ir::Ty) -> wir::Typ {
    match ty {
        ir::Ty::I1 => wir::Typ::I1,
        ir::Ty::I8 => wir::Typ::I8,
        ir::Ty::I32 => wir::Typ::I32,
        ir::Ty::Ptr => wir::Typ::Ptr,
    }
}

fn weaken_lbl(lbl: &ir::Lbl, lst: &SymTbl) -> wir::Opr {
    wir::Opr {
        typ: wir::Typ::Lbl,
        val: wir::Val::Lcl(lst.lookup(lbl.0).expect("undeclared label in IR")),
    }
}

fn weaken_op(op: &ir::Op, typ: wir::Typ, gst: &SymTbl, lst: &SymTbl) -> wir::Opr {
    wir::Opr {
        typ,
        val: match op {
            ir::Op::I1(v) => wir::Val::Int(*v as i64),
            ir::Op::I8(v) => wir::Val::Int(*v as i64),
            ir::Op::I32(v) => wir::Val::Int(*v as i64),
            ir::Op::Vreg(lid) => wir::Val::Lcl(lst.lookup(lid.0).expect("undeclared local in IR")),
            ir::Op::Glob(gid) => wir::Val::Lcl(gst.lookup(gid.0).expect("undeclared global in IR")),
        },
    }
}

fn weaken_is(is: &ir::Is, gst: &SymTbl, lst: &SymTbl) -> wir::Ins {
    match is {
        ir::Is::Bop { op, ty, l, r } => {
            let opc = match op {
                ir::Bo::Add => wir::Opc::Add,
                ir::Bo::Sub => wir::Opc::Sub,
                ir::Bo::Mul => wir::Opc::Mul,
                ir::Bo::Div => wir::Opc::Div,
                ir::Bo::Mod => wir::Opc::Mod,
            };
            let typ = weaken_ty(ty);
            let oprs = vec![weaken_op(l, typ, gst, lst), weaken_op(r, typ, gst, lst)];
            wir::Ins {
                opc,
                typ: Some(typ),
                oprs,
            }
        }
        ir::Is::Icmp { op, ty, l, r } => {
            let opc = match op {
                ir::Co::Lt => wir::Opc::Ilt,
                ir::Co::Le => wir::Opc::Ile,
                ir::Co::Eq => wir::Opc::Ieq,
                ir::Co::Ne => wir::Opc::Ine,
                ir::Co::Ge => wir::Opc::Ige,
                ir::Co::Gt => wir::Opc::Igt,
            };
            let optyp = weaken_ty(ty);
            let oprs = vec![weaken_op(l, optyp, gst, lst), weaken_op(r, optyp, gst, lst)];
            wir::Ins {
                opc,
                typ: Some(wir::Typ::I1),
                oprs,
            }
        }
        ir::Is::Alloca { ty } => wir::Ins {
            opc: wir::Opc::Alloca,
            typ: Some(weaken_ty(ty)),
            oprs: Vec::new(),
        },
        ir::Is::Ld { ty, p } => wir::Ins {
            opc: wir::Opc::Ld,
            typ: Some(weaken_ty(ty)),
            oprs: vec![weaken_op(p, wir::Typ::Ptr, gst, lst)],
        },
        ir::Is::St { ty, v, p } => wir::Ins {
            opc: wir::Opc::St,
            typ: None,
            oprs: vec![
                weaken_op(v, weaken_ty(ty), gst, lst),
                weaken_op(p, wir::Typ::Ptr, gst, lst),
            ],
        },
        ir::Is::Cal { rt, f, ps } => wir::Ins {
            opc: wir::Opc::Cal,
            typ: Some(weaken_ty(rt)),
            oprs: [weaken_op(f, wir::Typ::Fun, gst, lst)]
                .into_iter()
                .chain(
                    ps.iter()
                        .map(|(ty, p)| weaken_op(p, weaken_ty(ty), gst, lst)),
                )
                .collect(),
        },
        ir::Is::Phi { ty, vs } => {
            let typ = weaken_ty(ty);
            let oprs = vs
                .iter()
                .flat_map(|(v, lbl)| [weaken_op(v, typ, gst, lst), weaken_lbl(lbl, lst)])
                .collect();
            wir::Ins {
                opc: wir::Opc::Phi,
                typ: Some(typ),
                oprs,
            }
        }
    }
}

fn weaken_tm(tm: &ir::Tm, gst: &SymTbl, lst: &SymTbl) -> wir::Ins {
    match tm {
        ir::Tm::Ret { ty, v } => wir::Ins {
            opc: wir::Opc::Ret,
            typ: None,
            oprs: vec![weaken_op(v, weaken_ty(ty), gst, lst)],
        },
        ir::Tm::Jmp { lbl } => wir::Ins {
            opc: wir::Opc::Jmp,
            typ: None,
            oprs: vec![weaken_lbl(lbl, lst)],
        },
        ir::Tm::Br { c, t, e } => wir::Ins {
            opc: wir::Opc::Br,
            typ: None,
            oprs: vec![
                weaken_op(c, wir::Typ::I1, gst, lst),
                weaken_lbl(t, lst),
                weaken_lbl(e, lst),
            ],
        },
        ir::Tm::Unr => wir::Ins {
            opc: wir::Opc::Unr,
            typ: None,
            oprs: Vec::new(),
        },
    }
}

fn register_bb(bb: &ir::Bb, lst: &mut SymTbl) {
    for (uid, _) in bb.is.iter() {
        if let Some(uid) = uid {
            lst.insert(uid.0);
        } else {
            lst.insert_unnamed();
        }
    }
    lst.insert_unnamed();
}

fn walk_bb(bb: &ir::Bb, gst: &SymTbl, lst: &SymTbl, inss: &mut Vec<wir::Ins>) {
    for (_, is) in bb.is.iter() {
        inss.push(weaken_is(is, gst, lst));
    }
    inss.push(weaken_tm(&bb.tm, gst, lst));
}

fn weaken_fn(f: &ir::Fn, gst: &SymTbl) -> wir::Fun {
    let mut lst = SymTbl::new();
    let mut inss = Vec::new();
    for (ty, p) in f.ty.ps.iter().zip(f.ps.iter()) {
        lst.insert(p.0);
        inss.push(wir::Ins {
            opc: wir::Opc::Param,
            typ: Some(weaken_ty(ty)),
            oprs: Vec::new(),
        });
    }

    register_bb(&f.fb.s, &mut lst);
    for (lbl, bb) in f.fb.bs.iter() {
        lst.insert(lbl.0);
        register_bb(bb, &mut lst);
    }

    walk_bb(&f.fb.s, gst, &lst, &mut inss);
    for (_, bb) in f.fb.bs.iter() {
        inss.push(wir::Ins {
            opc: wir::Opc::Label,
            typ: Some(wir::Typ::Lbl),
            oprs: Vec::new(),
        });
        walk_bb(bb, gst, &lst, &mut inss);
    }

    wir::Fun {
        ret: weaken_ty(&f.ty.rt),
        inss,
        symmap: lst.into_map(),
    }
}

fn weaken_pr(pr: &ir::Pr) -> wir::Prg {
    let mut gst = SymTbl::new();
    for (gid, _) in pr.fdefs.iter() {
        gst.insert(gid.0);
    }
    let funs = pr.fdefs.iter().map(|(_, f)| weaken_fn(f, &gst)).collect();
    wir::Prg {
        funs,
        symmap: gst.into_map(),
    }
}
