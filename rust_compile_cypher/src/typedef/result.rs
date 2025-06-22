use std::collections::HashMap;

use super::{SortItem, Node, Relationship, SortItemIndex};

unsafe impl Sync for ResultSetInfo{}
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ResultSetInfo{
    pub limit:i64,
    pub skip:i64,
    pub ordered:bool,
    pub aggregated:bool,
    pub distinct:bool,
    pub sort_items:Vec<SortItemIndex>,
    pub header:ResultSetHeader,
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ResultSetHeader{
    pub columns:Vec<Column>,
    // pub orderBys:Vec<i64>,
}


#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct Column{
    pub name:String,
    pub alias:String,
    pub aggregated:bool,
    pub _type:ResultElementType,
}
impl Column{
    pub fn new(name:String,alias:String,aggregated:bool,_type:ResultElementType)->Self{
        // Column { name: name, alias: alias, aggregated: aggregated}
        Column { name: name, alias: alias, aggregated: aggregated, _type: _type }
    }
}


pub enum ResultElement{
    Node(Node),
    Relp(Relationship),

}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ResultElementType{
    Nul,
    Integer,
    Float,
    Doubel,
    Boolean,
    String,
    Node,
    Relationship,
    Path,
    List,
    Map,
    Field,
    GraphElement,
    Collection,
    Any,
}
impl Default for ResultElementType{
    fn default() -> Self {
        ResultElementType::Nul
    }
}


// pub struct Record{
//     record:HashMap<String,Result>
// }

// pub struct Result{
//     result:Vec<Record>,
//     header:HashMap<String,ResultElementType>,
//     row_count:i64,
// }