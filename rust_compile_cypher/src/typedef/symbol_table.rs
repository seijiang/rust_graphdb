use std::collections::HashMap;
use super::clause::PatternElement;

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct SymbolNode{
    pub id:usize,
    pub _type:SymbolNodeType,
    pub scope:SymbolNodeScope,
}

impl SymbolNode {
    pub fn new(id:usize,_type:SymbolNodeType,scope:SymbolNodeScope)->Self{
        SymbolNode { id, _type, scope }
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum SymbolNodeType{
    Constant,
    Node,  //(n:)  
    Relationship,  //()-[m:]-()
    Parameter,
    NamedPath, //p=()-[]-()
    Never(),
}

impl Default for SymbolNodeType{
    fn default() -> Self {
        SymbolNodeType::Never()
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum SymbolNodeScope{
    Local,  //MATCH (n:)-[r:]-(m:)
    Argument, // with a
    DerivedArgument, // with x unwind x
    Never(),
}

impl Default for SymbolNodeScope {
    fn default() -> Self {
        SymbolNodeScope::Never()
    }
}

#[derive(Default,Clone,PartialEq,Eq)]
pub struct SymbolTable{
    pub symbol_table_id:i64,//用于去除路径中重复边
    pub symbols:HashMap<String,SymbolNode>,
    pub named_paths:HashMap<String,Box<PatternElement>>
}

impl std::fmt::Debug for SymbolTable{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f,"    Symbol Table(id:{}):",self.symbol_table_id);
        for symbol in &self.symbols {
            writeln!(f,"       Symbol:[{}]  ID:{}  Type:{:?}   Scope:{:?}",&symbol.0,&symbol.1.id,&symbol.1._type,&symbol.1.scope);
        }
        return Ok(());
    }
}

impl SymbolTable{
    pub fn is_empty(&self)->bool{
        return self.symbols.is_empty() && self.named_paths.is_empty()
    }
}