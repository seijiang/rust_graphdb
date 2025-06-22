use std::{collections::{HashMap, HashSet}, fmt::Debug, cell::RefCell, rc::Rc, mem::swap};
use chrono::{NaiveDateTime, NaiveDate};
use eq_float::{F64, F32};
use lmdb_rs::{DbHandle, Transaction, Database, DbFlags};

use crate::typedef::expression::*;
use crate::typedef::clause::{NodePattern,RelationshipPattern};
use crate::typedef::EdgeIterator;
use super::{SymbolTable, StringPredicateExpression, VertexIterator, runtime_context::{self, RuntimeContext}, NodeKey, NodeValue, FinalNode, IteratorWrapper, EdgeKey, Type};
//边方向
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum LinkDirection {
    RightToLeft,
    LeftToRight,
    NotSpecified,
    Never,
}
impl Default for LinkDirection {
    fn default() -> Self { LinkDirection::Never }
}

//指示点或边来自哪种类型的子句
//类似MATCH (a:Film),(b:City) CREATE (a)-[r:BORN_IN]->(b)很需要
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Derivation {
    MATCHED,   // referred in match clause
    ARGUMENT,  // unmatched argument
    CREATED,   // unmatched in create clause
    MERGED,    // unmatched relationship in merge clause
    Never(),
}

impl Default for Derivation {
    fn default() -> Self { Derivation::Never() }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum PropertyType{
    Parameter,//{id:$id}
    Value,//{id:1}
    Variable,//unwind [1] as cid match (n{id:cid}) return n
    Never,
}
impl Default for PropertyType {
    fn default() -> Self { PropertyType::Never }
}

#[derive(Debug,Clone,PartialEq,Eq,PartialOrd)]
pub enum PropertyValue{
    Bool(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    Float(F32),
    Double(F64),
    // Date(String),
    // DateTime(String),
    String(String),//Date和DateTime按String处理
    Blob(Vec<u8>),//二进制
    Variable(String),
    Parameter(String),
    List(Box<Vec<PropertyValue>>),
    Never,
    // value:data,
}

impl Default for PropertyValue {
    fn default() -> Self { PropertyValue::Never }
}

impl PropertyValue{
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        match self{
            PropertyValue::Bool(arg) => res.push_str(&arg.to_string()),
            PropertyValue::Int8(arg) => res.push_str(&arg.to_string()),
            PropertyValue::Int16(arg) => res.push_str(&arg.to_string()),
            PropertyValue::Int32(arg) => res.push_str(&arg.to_string()),
            PropertyValue::Int64(arg) => res.push_str(&arg.to_string()),
            PropertyValue::Float(arg) => res.push_str(&arg.to_string()),
            PropertyValue::Double(arg) => res.push_str(&arg.to_string()),
            // PropertyValue::Date(arg) => res.push_str(&arg.to_string()),
            // PropertyValue::DateTime(arg) => res.push_str(&arg.to_string()),
            PropertyValue::String(arg) => res.push_str(&format!("\"{}\"",arg)),
            PropertyValue::Blob(arg) => res.push_str(&String::from_utf8_lossy(&arg).to_string()),
            PropertyValue::Variable(arg) => res.push_str(&format!("\"{}\"",arg)),
            PropertyValue::Parameter(arg) => res.push_str(&format!("\"{}\"",arg)),
            PropertyValue::List(arg) => {
                res.push_str("{");
                for p in &**arg{
                    res.push_str(&format!("{},",&p.print_to_string()));
                }
                if arg.len()>0{res.pop();}
                res.push_str("}");
            },
            PropertyValue::Never => res.push_str("null"),
        }
        return res;
    }

    pub fn all_type_to_string(&self)->String{
        return match self{
            PropertyValue::Bool(arg) => arg.to_string(),
            PropertyValue::Int8(arg) => arg.to_string(),
            PropertyValue::Int16(arg) => arg.to_string(),
            PropertyValue::Int32(arg) => arg.to_string(),
            PropertyValue::Int64(arg) => arg.to_string(),
            PropertyValue::Float(arg) => arg.to_string(),
            PropertyValue::Double(arg) => arg.to_string(),
            // PropertyValue::Date(arg) => arg.to_string(),
            // PropertyValue::DateTime(arg) => arg.to_string(),
            PropertyValue::String(arg) => arg.to_string(),
            PropertyValue::Blob(arg) => String::from_utf8_lossy(arg).to_string(),
            PropertyValue::Variable(arg) => arg.to_string(),
            PropertyValue::Parameter(arg) => arg.to_string(),
            PropertyValue::List(arg) => {
                panic!("list to string not supported")
            },
            PropertyValue::Never => "".to_string(),
        }
    }
    //-1表示有非数字的存在,0表示self小,1表示相等,2表示self大
    pub fn compare_between_int_and_double(&self,other:&PropertyValue)->i32{
        if !self.is_numeric()||!other.is_numeric(){return -1;}
        let mut self_value=F64::default();
        let mut other_value=F64::default();
        if self.is_integer(){
            self_value=F64(self.to_integer() as f64);
        }
        else{
            self_value=F64(self.to_real().0);
        }
        if other.is_integer(){
            other_value=F64(other.to_integer() as f64);
        }
        else{
            other_value=F64(other.to_real().0);
        }
        if self_value<other_value{return 0;}
        else if self_value==other_value{return 1;}
        else {return 2;}
    }

    //根据不同的prop_type创建default值,op_remove用到
    pub fn create_default_by_type(type_:Type)->PropertyValue{
        return match type_{
            Type::TypeBool=>{PropertyValue::Bool(Default::default())},
            Type::TypeString => {PropertyValue::String(Default::default())},
            Type::TypeInt => {PropertyValue::Int64(Default::default())},
            Type::TypeFloat => {PropertyValue::Float(Default::default())},
            Type::TypeDate => {PropertyValue::String(Default::default())},
            Type::TypeDatetime => {PropertyValue::String(Default::default())}
        }
    }

    pub fn to_expr(&self)->ExprType{
        match self{
            PropertyValue::Bool(arg) => ExprType::BoolLiteral(arg.clone()),
            PropertyValue::Int8(arg) => ExprType::IntegerLiteral(*arg as i64),
            PropertyValue::Int16(arg) => ExprType::IntegerLiteral(*arg as i64),
            PropertyValue::Int32(arg) => ExprType::IntegerLiteral(*arg as i64),
            PropertyValue::Int64(arg) => ExprType::IntegerLiteral(*arg as i64),
            PropertyValue::Float(arg) => ExprType::DoubleLiteral(F64(arg.0 as f64)),
            PropertyValue::Double(arg) => ExprType::DoubleLiteral(arg.clone()),
            // PropertyValue::Date(arg) => ExprType::StringLiteral(arg.clone()),
            // PropertyValue::DateTime(arg) => ExprType::StringLiteral(arg.clone()),
            PropertyValue::String(arg) => ExprType::StringLiteral(arg.clone()),
            PropertyValue::Blob(arg) => todo!("blob type not supported yet"),
            PropertyValue::Variable(arg) => ExprType::Variable { variable_name: arg.clone() },
            PropertyValue::Parameter(arg) => ExprType::Parameter(arg.clone()),
            PropertyValue::List(arg) => {
                let mut vec_expr=Vec::<ExprType>::default();
                for property in &**arg{
                    vec_expr.push(property.to_expr());
                }
                ExprType::List(Box::new(vec_expr))
            },
            PropertyValue::Never => todo!(),
        }
    }

    pub fn is_nul(&self)->bool{
        if let PropertyValue::Never = self{
            return true;
        }
        return false;
    }
    pub fn is_string(&self)->bool{
        if let PropertyValue::String(_)=self{
            return true;
        }
        return false;
    }
    pub fn is_variable(&self)->bool{
        if let PropertyValue::Variable(_)=self{
            return true;
        }
        return false;
    }
    pub fn is_parameter(&self)->bool{
        if let PropertyValue::Parameter(_)=self{
            return true;
        }
        return false;
    }
    pub fn is_numeric(&self)->bool{
        return self.is_integer()||self.is_real();
    }
    pub fn is_integer(&self)->bool{
        match self {
            PropertyValue::Int8(_) => {return true},
            PropertyValue::Int16(_) => {return true},
            PropertyValue::Int32(_) => {return true},
            PropertyValue::Int64(_) => {return true},
            _=>{
                return false;
            }
        }
    }
    pub fn is_real(&self)->bool{
        match self {
            PropertyValue::Float(arg) => {return true},
            PropertyValue::Double(arg) => {return true},
            _=>{
                return false;
            }
        }
    }
    pub fn is_bool(&self)->bool{
        return match self{
            PropertyValue::Bool(_) => true,
            _ => false,
        }
    }
    pub fn is_date(&self)->bool{
        return match self{
            PropertyValue::String(arg)=>{
                NaiveDate::parse_from_str(arg, "%Y-%m-%d").is_ok()
            },
            _=>false,
        };
    }
    pub fn is_datetime(&self)->bool{
        return match self{
            PropertyValue::String(arg)=>{
                NaiveDateTime::parse_from_str( arg, "%Y-%m-%d %H:%M:%S").is_ok()
            },
            _=>false,
        };
    }
    pub fn is_list(&self)->bool{
        return match self {
            PropertyValue::List(_) => true,
            _ => false,
        }
    }
    pub fn to_bool(&self)->bool{
        match self {
            PropertyValue::Bool(arg)=>{return *arg;}
            _=>{panic!("not bool");}
        }
    }
    pub fn to_integer(&self)->i64{
        match self {
            PropertyValue::Int8(arg) => {return arg.clone() as i64},
            PropertyValue::Int16(arg) => {return  arg.clone() as i64},
            PropertyValue::Int32(arg) => {return  arg.clone() as i64},
            PropertyValue::Int64(arg) => {return  arg.clone()},
            _=>{
                panic!("not integer");
            }
        }
    }
    pub fn to_real(&self)->F64{
        match self {
            PropertyValue::Float(arg) => {return F64(arg.0.clone() as f64)},
            PropertyValue::Double(arg) => {return arg.clone()},
            _=>{
                panic!("not real");
            }
        }
    }
    pub fn to_string(&self)->&String{
        match self{
            PropertyValue::String(arg) => return arg,
            PropertyValue::Variable(arg) => return arg,
            PropertyValue::Parameter(arg) => return arg,
            _=>panic!("not string")
        }
    }
    pub fn to_list(&self)->&Vec<PropertyValue>{
        match self{
            PropertyValue::List(arg) => return &**arg,
            _ => panic!("not list"),
        }
    }
}
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct Property{
    pub field:String,
    pub value:PropertyValue,
    pub property_type:PropertyType,
    // value:data,
}

impl Property{
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        res.push_str(&format!("\"{}\": ",self.field));
        res.push_str(&self.value.print_to_string());
        return res;
    }
    pub fn to_string(&self)->String{
        match self.property_type{
            PropertyType::Parameter => {if let PropertyValue::Parameter(p)=&self.value{return p.to_string();}},
            PropertyType::Value => panic!("not string"),
            PropertyType::Variable => {if let PropertyValue::Variable(p)=&self.value{return p.to_string();}},
            PropertyType::Never => panic!("not string"),
        }
        panic!("not string");
    }
}
#[derive(Default,Debug,Clone,PartialEq)]
pub struct Node{
    pub id:i64,//pattern graph中id
    pub name:String,
    pub labels:Vec<String>,
    pub properties:Vec<Property>,// e.g. {name:'Tom Hanks'}, {name:$name}
    pub rhs_rels:Vec<i64>,  // rhs relationship ids
    pub lhs_rels:Vec<i64>,  // lhs relationship ids
    pub derivation:Derivation,
    pub cursor_index:i64,
    pub iterator:IteratorWrapper,
    // pub vid:i64,
    pub key:NodeKey,//lmdb中的key
    // lgraph::VIter it_,
    // lgraph::VertexId vid_ = -1,  // the cache vid of iterator
    // bool materialized_ = false,
    pub visited:bool
}

impl Node{
    // pub fn print_record(&self)->String{
    //     let mut res=String::default();
    //     res.push_str("Node:{");
    //     res.push_str("labels:{");
    //     for label in &self.iterator.get_node().labels{
    //         res.push_str(label);
    //         res.push_str(",")
    //     }
    //     res.push_str("},");
    //     res.push_str("properties:{");
    //     for property in &self.iterator.get_node().properties{
    //         res.push_str(&format!("{:?},",property));
    //     }
    //     res.push_str("}");
    //     res.push_str("}");
    //     return res;
    // }
    // pub fn new_iterator(&mut self,runtime_context:&mut RuntimeContext){
    //     self.iterator_index=runtime_context.vertex_cursors.len() as i64;
    // }
    // pub fn initialize_iterator(&mut self,runtime_context:&mut RuntimeContext)->bool{
    //     return self.iterator.initialize(runtime_context);
    // }

    //从迭代器中或结构体缓存中获取vid
    // pub fn pull_vid(&mut self,runtime_context:&mut RuntimeContext)->i64{
    //     if self.vid>=0{return self.vid;}
    //     if self.iterator.is_valid(runtime_context){self.vid=self.iterator.get_curr_node().vid;}
    //     return self.vid;
    // }
    //设置结构体缓存的vid，并将迭代器移动到相应的位置
    pub fn push_vid(&mut self,vid:i64,runtime_context:&mut RuntimeContext){
        // println!("self.iterator:{},self.vid:{}, vid:{}",self.iterator.is_valid(),self.vid,vid);
        // self.vid=vid;
        // if self.iterator.it.is_none(){self.new_iterator(runtime_context);}
        if !self.iterator.is_valid(runtime_context){return;}
        if vid<0{
            self.iterator=IteratorWrapper::default();
        }
        else{
            self.iterator.goto(runtime_context, vid);
        }
    }
    pub fn next(&mut self,runtime_context:&mut RuntimeContext)->bool{
        return self.iterator.next(runtime_context);
    }

    pub fn is_valid_after_materialize(&mut self,runtime_context:&mut RuntimeContext)->bool{
        let vid=self.iterator.get_curr_node().vid;
        if !self.iterator.is_valid(runtime_context) && vid>=0{
            self.iterator.initialize(runtime_context);
            self.iterator.goto(runtime_context, vid);
        }
        return self.iterator.is_valid(runtime_context);
    }
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct Relationship {
    pub id:i64,//pattern graph中id
    pub name:String,
    pub labels:Vec<String>,
    pub properties:Vec<Property>,
    pub lhs:i64,
    pub rhs:i64,
    // lgraph::EIter it_,
    pub cursor_index:i64,
    pub direction:LinkDirection,
    pub derivation:Derivation,
    pub min_hop:i64,
    pub max_hop:i64,
    pub cursor_start:usize,//可变长的关系，迭代器索引的起始位置
    pub effective_hops:Vec<usize>,
    pub iterator:EdgeIterator,
    // pub iterator_index:i64,
    pub path:Path
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct Path{
    pub dirs:Vec<bool>, //路径的方向
    pub lids:Vec<usize>,    //标签的id
    pub ids:Vec<i64>,   //存放边点的id序列
}

impl Path{
    pub fn append(&mut self,edge_key:&EdgeKey){
        if(self.ids.last().unwrap()==&edge_key.src_key.vid){
            self.ids.push(edge_key.eid);
            self.ids.push(edge_key.dst_key.vid);
            self.dirs.push(true);
        }else if(self.ids.last().unwrap()==&edge_key.dst_key.vid){
            self.ids.push(edge_key.eid);
            self.ids.push(edge_key.src_key.vid);
            self.dirs.push(false);
        }else{
            panic!("the edge doesn`t match the path` end")
        }
    }
    pub fn pop_back(&mut self){
        self.dirs.pop();
        self.ids.pop();
        self.ids.pop();
    }
    pub fn clear(&mut self){
        self.dirs.clear();
        self.ids.clear();
    }
    pub fn set_start(&mut self,start_id:i64){
        if(self.dirs.len()!=0){
            panic!("can not set start for path");
        }
        self.ids.clear();
        self.ids.push(start_id);
    }
}

// impl Relationship{
//     pub fn initialize_iterator(&mut self,runtime_context:&mut RuntimeContext,start:Rc<RefCell<Node>>,neighbor:Rc<RefCell<Node>>,link_direction:&LinkDirection)->bool{
//         return self.iterator.initialize(runtime_context, start,relp,neighbor, link_direction);
//     }
// }

#[derive(Default,Clone,PartialEq)]
pub struct PatternGraph{
    pub nodes:Vec<Rc<RefCell<Node>>>,
    pub relationships:Vec<Rc<RefCell<Relationship>>>,
    pub next_nid:i64,//加入点时使用,指示下一个可用的nid
    pub next_rid:i64,//加入边时使用,指示下一个可用的rid
    pub node_map:HashMap<String,i64>,
    pub relp_map:HashMap<String,i64>,
    pub symbol_table:SymbolTable,
    // for relationship uniqueness
}

impl Debug for PatternGraph{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"Pattern Graph:\n");
        if self.nodes.is_empty() && self.relationships.is_empty(){
            writeln!(f,"        empty graph");
        }
        for node in &self.nodes{
            write!(f,"        N[{}] {}:\n",node.borrow().id,node.borrow().name);
            write!(f,"            labels:");
            for label in &node.borrow().labels{
                write!(f,"{}  ",label);
            }
            write!(f,"\n");
        }
        for relationship in &self.relationships{
            let direction=match relationship.borrow().direction{
                LinkDirection::RightToLeft => "<--",
                LinkDirection::LeftToRight => "-->",
                _ => "--",
            };
            write!(f,"        R[{} {} {}] {}:\n",relationship.borrow().lhs,direction,relationship.borrow().rhs,relationship.borrow().name);
            write!(f,"            labels:");
            for label in &relationship.borrow().labels{
                write!(f,"{}  ",label);
            }
            write!(f,"\n");
        }
        return Ok(());
    }
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ExpandEdge{pub start_id:i64,pub relp_id:i64,pub end_id:i64,pub direction:LinkDirection}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ExpandStream(pub Vec<ExpandEdge>);

impl PatternGraph{
    //判断(忽略或不忽略created和merged的情况下)是不是一个单独的点
    pub fn is_hanging(&self,start_node:i64,ignore_created:bool)->bool{
        let node=&self.nodes[start_node as usize];
        for relp in &node.borrow().rhs_rels{
            let r=&self.relationships[*relp as usize];
            if(!ignore_created || r.borrow().derivation!=Derivation::CREATED || self.nodes[r.borrow().rhs as usize].borrow().derivation!=Derivation::CREATED
                || r.borrow().derivation!=Derivation::MERGED || self.nodes[r.borrow().rhs as usize].borrow().derivation!=Derivation::MERGED){
                    return false;
                }
        }
        for relp in &node.borrow().lhs_rels{
            let r=&self.relationships[*relp as usize];
            if(!ignore_created || r.borrow().derivation!=Derivation::CREATED || self.nodes[r.borrow().lhs as usize].borrow().derivation!=Derivation::CREATED
                || r.borrow().derivation!=Derivation::MERGED || self.nodes[r.borrow().lhs as usize].borrow().derivation!=Derivation::MERGED){
                    return false;
                }
        }
        return true;
    }
    //深度优先遍历寻找极大连通子图
    pub fn collect_expand_stream(&mut self,start_node:i64,ignore_created:bool)->ExpandStream{
        let mut expand_stream=ExpandStream::default();
        self.nodes[start_node as usize].borrow_mut().visited=true;
        if self.is_hanging(start_node, ignore_created){
            expand_stream.0.push(ExpandEdge { start_id: start_node, relp_id: -1, end_id: -1 ,direction:LinkDirection::Never});
            return expand_stream;
        }
        let mut stack=Vec::<i64>::default();
        stack.push(start_node);
        // println!("start node:{}",start_node);
        //每次遍历curr_node中所有邻点,找到满足条件的边id最小的三元组,然后将邻居加入stack
        while(!stack.is_empty()){
            let curr_node=&self.nodes[stack[stack.len()-1] as usize];
            let mut relp=-1;
            let mut neighbor_node=0;
            let mut direction=LinkDirection::NotSpecified;
            for right_r in &curr_node.borrow().rhs_rels{
                let r=&self.relationships[*right_r as usize];
                let neighbor=&self.nodes[r.borrow().rhs as usize];
                if curr_node.borrow().id==neighbor.borrow().id{todo!("self loop not implemented yet");}
                if !neighbor.borrow().visited && (!ignore_created || 
                    (neighbor.borrow().derivation!=Derivation::CREATED &&neighbor.borrow().derivation!=Derivation::MERGED)){
                        relp=r.borrow().id;
                        neighbor_node=neighbor.borrow().id;
                        direction=LinkDirection::LeftToRight;
                        break;
                    }
            }
            for left_r in &curr_node.borrow().lhs_rels{
                let r=&self.relationships[*left_r as usize];
                let neighbor=&self.nodes[r.borrow().lhs as usize];
                if curr_node.borrow().id==neighbor.borrow().id{todo!("self loop not implemented yet");}
                if !neighbor.borrow().visited && (!ignore_created || 
                    (neighbor.borrow().derivation!=Derivation::CREATED &&neighbor.borrow().derivation!=Derivation::MERGED))
                    && (relp<0 || (relp>=0 &&r.borrow().id<relp)){
                        relp=r.borrow().id;
                        neighbor_node=neighbor.borrow().id;
                        direction=LinkDirection::RightToLeft;
                        break;
                    }
            }
            // println!("curr:{},relp:{},neighbor:{}",curr_node.borrow().id,relp,neighbor_node);
            if relp<0{stack.pop();continue;}
            expand_stream.0.push(ExpandEdge { start_id: curr_node.borrow().id, relp_id: relp, end_id: neighbor_node, direction:direction });
            stack.push(neighbor_node);
            self.nodes[neighbor_node as usize].borrow_mut().visited=true;
        }
        return expand_stream;
    }
    //通过起点将match clause涉及到的点和边分成多个极大连通子图,每个连通子图由多个三元组构成
    pub fn collect_expand_streams(&mut self,start_nodes:Vec<i64>,ignore_created:bool)->Vec<ExpandStream>{
        let mut expand_streams=Vec::<ExpandStream>::default();
        for start_node in start_nodes{
            let node=&self.nodes[start_node as usize];
            if !node.borrow().visited && node.borrow().derivation!=Derivation::CREATED && node.borrow().derivation!=Derivation::MERGED{
                let expand_stream=self.collect_expand_stream(start_node, ignore_created);
                if !expand_stream.0.is_empty(){expand_streams.push(expand_stream);}
            }
        }
        return expand_streams;
    }
    pub fn fetch_properties(pattern_properties:&HashMap<String,ExprType>)->Vec<Property>{
        let mut properties=Vec::<Property>::default();
        // if pattern_properties.len()>1{todo!("fetch more than one properties not implemented yet");}
        for property in pattern_properties{
            let mut temp_property=Property::default();
            temp_property.field=property.0.to_string();
            if property.1.get_type()==ExprTypeName::Parameter{
                temp_property.property_type=PropertyType::Parameter;
            }
            else if property.1.get_type()==ExprTypeName::Variable{
                temp_property.property_type=PropertyType::Variable;
            }
            else {temp_property.property_type=PropertyType::Value;}
            temp_property.value=property.1.expr_to_property_value();
            properties.push(temp_property);
        }
        return properties;
    }

    pub fn get_node(&self,node_id:i64)->Option<Rc<RefCell<Node>>>{
        if node_id as usize>=self.nodes.len(){return None;}
        return Some(self.nodes[node_id as usize].clone());
    }
    pub fn get_node_by_name(&self,name:&String)->Option<Rc<RefCell<Node>>>{
        let id=self.node_map.get(name);
        if id.is_none(){return None;}
        return self.get_node(*id.unwrap());
    }
    pub fn get_relp(&self,relp_id:i64)->Option<Rc<RefCell<Relationship>>>{
        if relp_id as usize>=self.relationships.len(){return None;}
        return Some(self.relationships[relp_id as usize].clone());
    }
    pub fn get_relp_by_name(&self,name:&String)->Option<Rc<RefCell<Relationship>>>{
        let id=self.relp_map.get(name);
        if id.is_none(){return None;}
        return self.get_relp(*id.unwrap());
    }
    pub fn add_node(&mut self,name:String,labels:Vec<String>,properties:Vec<Property>,derivation:Derivation)->i64{
        let nid=self.next_nid;
        self.nodes.push(Rc::new(RefCell::new(Node { id: nid, name: name.clone(), labels: labels, properties: properties, rhs_rels: Vec::<i64>::default(), lhs_rels: Vec::<i64>::default(),derivation:derivation,visited:false, iterator: Default::default(), key: Default::default(), cursor_index: -1 })));
        self.node_map.insert(name, nid);
        self.next_nid+=1;
        return nid;
    }

    pub fn add_relationship(&mut self,name:String,labels:Vec<String>,properties:Vec<Property>,lhs:i64,rhs:i64,direction:LinkDirection,min_hop:i64,max_hop:i64,derivation:Derivation,effective_hops:Vec<usize>)->i64{
        let rid=self.next_rid;
        // self.relationships.push(Rc::new(RefCell::new(Relationship{id:rid, name:name.clone(), labels:labels, properties:properties, lhs:lhs, rhs:rhs, direction:direction,derivation:derivation, min_hop:min_hop, max_hop:max_hop, iterator: Default::default(), iterator_index: -1 })));
        self.relationships.push(Rc::new(RefCell::new(Relationship{id:rid, name:name.clone(), labels:labels, properties:properties, lhs:lhs, rhs:rhs, direction:direction,derivation:derivation, min_hop:min_hop, max_hop:max_hop,  iterator: Default::default(),cursor_start:0, cursor_index: -1, path:  Default::default(), effective_hops,})));
        self.relp_map.insert(name, rid);
        self.next_rid+=1;
        if(!self.nodes[lhs as usize].borrow().rhs_rels.contains(&rid)){
            self.nodes[lhs as usize].borrow_mut().rhs_rels.push(rid);
        }
        if(!self.nodes[rhs as usize].borrow().lhs_rels.contains(&rid)){
            self.nodes[rhs as usize].borrow_mut().lhs_rels.push(rid);
        }
        return rid;
    }

    pub fn build_or_update_node(&mut self,node_pattern:NodePattern,derivation:Derivation)->i64{
        let name=node_pattern.variable.clone();
        let labels=node_pattern.labels.clone();
        let properties=Self::fetch_properties(&node_pattern.properties);
        if self.node_map.contains_key(&name){
            let id=*self.node_map.get(&name).unwrap() as usize;
            self.nodes[id].borrow_mut().labels=labels;
            self.nodes[id].borrow_mut().properties=properties;
            return id as i64;
        }
        else{
            return self.add_node(name, labels, properties,derivation);
        }
    }

    pub fn build_or_update_relationship(&mut self,relationship_pattern:RelationshipPattern,mut lhs:i64,mut rhs:i64,derivation:Derivation)->i64{
        let direction=relationship_pattern.direction;
        let name=relationship_pattern.rd.variable;
        let labels=relationship_pattern.rd.labels;
        let properties=Self::fetch_properties(&relationship_pattern.rd.properties);
        let range=relationship_pattern.rd.range_literal;
        if(self.relp_map.contains_key(&name)){
            todo!("not implemented yet");
        }
        if direction==LinkDirection::RightToLeft{swap(&mut lhs, &mut rhs);}
        return self.add_relationship(name, labels, properties, lhs, rhs, direction, range.0, range.1,derivation,relationship_pattern.rd.effective_hops);
    }
}