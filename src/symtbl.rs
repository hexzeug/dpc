use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SymTbl {
    tbl: HashMap<&'static str, u32>,
    map: Vec<Option<&'static str>>,
}

impl SymTbl {
    pub fn new() -> Self {
        Self {
            tbl: HashMap::new(),
            map: Vec::new(),
        }
    }

    pub fn insert(&mut self, sym: &'static str) -> u32 {
        let id = self.map.len() as u32;
        self.tbl.insert(sym, id);
        self.map.push(Some(sym));
        id
    }

    pub fn insert_unnamed(&mut self) -> u32 {
        let id = self.map.len() as u32;
        self.map.push(None);
        id
    }

    pub fn lookup(&self, sym: &'static str) -> Option<u32> {
        self.tbl.get(sym).copied()
    }

    pub fn into_map(self) -> Vec<Option<&'static str>> {
        self.map
    }
}
