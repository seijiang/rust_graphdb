use std::collections::{HashMap,HashSet};
use crate::typedef::Type;
use serde::{Serialize,Deserialize};

//BaseNode包含标签集、属性名与类型映射集。一个BaseNode实例对应一个结点可行的结构
//String表示label名或属性名,第一个bool表示是否可选,Type为属性类型,第二个bool表示是否是主键
#[derive(Default,Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct SchemaBaseNode{
    pub labels:HashSet<String>,
    pub properties:HashMap<String,(bool,Type,bool)>,
}

impl ToString for SchemaBaseNode{
    fn to_string(&self) -> String {
        format!("base node:({:?},{:?})", self.labels,self.properties)
    }
}

//Node实例表示一个点模式,包含所有可行的结构
#[derive(Default,Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct SchemaNode{
    pub type_name:String,
    pub base_nodes:Vec<SchemaBaseNode>,
}

impl ToString for SchemaNode{
    fn to_string(&self) -> String {
        let mut str=String::default();
        for base_node in &self.base_nodes {
            str.push_str(&base_node.to_string());
        }
        format!("{}:{}", self.type_name,str)
    }
}

//BaseEdgeType为一条边的可行结构，即端点的点类型，中间点的模式
#[derive(Default,Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct SchemaBaseEdge{
    // pub triples:Vec<(BaseNodeType,BaseNodeType,BaseNodeType)>,
    pub src_type_name:String,
    pub mid_node:SchemaBaseNode,
    pub dst_type_name:String,
}

impl ToString for SchemaBaseEdge{
    fn to_string(&self) -> String {
        format!("src type:{},mid node:{},dst type:{}", self.src_type_name,self.mid_node.to_string(),self.dst_type_name)
    }
}

//Edge实例为边模式，包含所有可行的结构
#[derive(Default,Debug,Clone,Serialize,Deserialize)]
pub struct SchemaEdge{
    pub type_name:String,
    pub base_edges:Vec<SchemaBaseEdge>,
    //pub schema:HashMap<String,Vec<BaseEdgeType>>,
}

//Graph实例为图模式，包含所有点、边到模式的映射
#[derive(Default,Debug,Clone,Serialize,Deserialize)]
pub struct SchemaGraph{
    pub type_name:String,
    pub nodes:HashMap<String,SchemaNode>,
    pub edges:HashMap<String,SchemaEdge>,
}