use std::rc::Rc;

use crate::{ir, isel::tiles};

use super::tile;

#[derive(Debug)]
pub struct Isel {
    tiles: Vec<Rc<tile::Tile>>,
    dp: Vec<(u32, Option<Rc<tile::Tile>>)>,
}

impl Isel {
    pub fn new() -> Self {
        Self {
            tiles: tiles::tiles().into_iter().map(Rc::new).collect(),
            dp: Vec::new(),
        }
    }

    pub fn select(&mut self, f: &ir::Fn) {
        self.select_bb(&f.fb.s);
        for (_, bb) in f.fb.bs.iter() {
            self.select_bb(bb);
        }
    }

    fn select_bb(&mut self, bb: &ir::Bb) {
        for (_, is) in bb.is.iter() {
            self.dp.push((u32::MAX, None));
            let (min_cost, min_tile) = self.dp.last_mut().unwrap();
            for tile in self.tiles.iter() {
                if tile.pat.matches_is(is) && tile.cost < *min_cost {
                    *min_cost = tile.cost;
                    min_tile.replace(tile.clone());
                }
            }
        }
        self.dp.push((u32::MAX, None));
        let (min_cost, min_tile) = self.dp.last_mut().unwrap();
        for tile in self.tiles.iter() {
            if tile.pat.matches_tm(&bb.tm) && tile.cost < *min_cost {
                *min_cost = tile.cost;
                min_tile.replace(tile.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ret_0() {
        let mut isel = Isel::new();
        let p = ir::des::Deserial::deserialize(
            "
define i32 @foo() {
    ret i32 0
}
            ",
        )
        .unwrap();
        isel.select(&p.fdefs[0].1);
        assert_eq!(isel.dp.len(), 1);
        assert_eq!(isel.dp[0].0, 2);
        assert!(isel.dp[0].1.is_some());
        assert_eq!(
            isel.dp[0].1.as_ref().unwrap().pat,
            tile::IsPat::Ret {
                v_pat: tile::Pat::Leaf
            }
        )
    }
}
