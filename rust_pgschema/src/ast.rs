use std::collections::{HashSet,HashMap};
use std::default::Default;
use serde::{Deserialize, Serialize};
//作为自定义visitor中函数的返回值
#[derive(Debug)]
pub enum VisitorReturnType{
    StringLiteral{str:String},
    Property{property_name:String,is_optional:bool,property_type:Type},
    Properties(HashMap<String,(bool,Type,bool)>),
    Node(Vec<BaseNode>),
    MiddleNode{type_name:String,label_property_spec:Box<VisitorReturnType>},
    Never(),
}
impl Default for VisitorReturnType {
    fn default() -> Self { VisitorReturnType::Never() }
}

//属性名对应的类型
#[derive(Debug,Eq, Hash, PartialEq,Clone,Serialize, Deserialize)]
pub enum Type{
    TypeString,
    TypeInt,
    TypeBool,
    TypeFloat,
    TypeDate,
    TypeDatetime,
}

//BaseNode包含标签集、属性名与类型映射集。一个BaseNode实例对应一个结点可行的结构
//String表示label名或属性名,bool表示是否可选,Type为属性类型,最后一个bool表示是否是主键
#[derive(Default,Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct BaseNode{
    pub labels:HashSet<String>,
    pub properties:HashMap<String,(bool,Type,bool)>,
}

//Node实例表示一个点模式,包含所有可行的结构
#[derive(Default,Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Node{
    pub type_name:String,
    pub base_nodes:Vec<BaseNode>,
}

//BaseEdgeType为一条边的可行结构，即端点的点类型，中间点的模式
#[derive(Default,Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct BaseEdge{
    // pub triples:Vec<(BaseNodeType,BaseNodeType,BaseNodeType)>,
    pub src_type_name:String,
    pub mid_node:BaseNode,
    pub dst_type_name:String,
}

//Edge实例为边模式，包含所有可行的结构
#[derive(Default,Debug,Clone,Serialize,Deserialize)]
pub struct Edge{
    pub type_name:String,
    pub base_edges:Vec<BaseEdge>,
    //pub schema:HashMap<String,Vec<BaseEdgeType>>,
}

//Graph实例为图模式，包含所有点、边到模式的映射
#[derive(Default,Debug,Clone,Serialize,Deserialize)]
pub struct Graph{
    pub type_name:String,
    pub nodes:HashMap<String,Node>,
    pub edges:HashMap<String,Edge>,
}

#[derive(Default,Debug,Clone, Serialize, Deserialize)]
//将PrimaryKey作为key,vid作为value存入临时数据库
//导入边的时候通过PrimaryKey获得vid
pub struct PrimaryKey{
    pub type_name:String,
    pub primary_id:String,
}

//NodeKey唯一标识实际数据中的一个点
#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct NodeKey{
	pub vid:i64,
}

//EdgeKey唯一标识实际数据中的一条边
#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct EdgeKey{
    pub eid:i64,
    pub src_key:NodeKey,
    pub dst_key:NodeKey
}

//NodeValue存储实际的数据中的一个点的信息
#[derive(Default,Debug,Serialize, Deserialize,Clone)]
pub struct NodeValue{
	pub labels:HashSet<String>,
    //第一个String为prop_name,第二个String为数据中的值,Type为属性类型,bool为是否可选
	pub properties:HashMap<String,(String,Type,bool)>,
}

//EdgeValue存储实际的数据中的一条边的信息
#[derive(Default,Debug,Serialize, Deserialize)]
pub struct EdgeValue{
	pub labels:HashSet<String>,
    //第一个String为prop_name,第二个String为数据中的值,Type为属性类型,bool为是否可选
	pub properties:HashMap<String,(String,Type,bool)>,
}

//以NodeKey和是否是源点作为Key
//用来索引某点的出边和入边
#[derive(Default,Debug,Serialize, Deserialize)]
pub struct VertexEdgeKey{
    pub src_key:NodeKey,
    pub is_src:bool
}

#[derive(Default,Debug,Serialize, Deserialize)]
pub struct VertexEdgeValue{
    pub eid:i64,
    pub dst_key:NodeKey,
}

#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct VertexIndexKey{
    pub label:String,
    pub field_name:String,
    pub field_data:String,
    pub vid:i64,
}


#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct VertexIndexValue{
    pub count:usize,
    pub vids:Vec<i64>,
}

