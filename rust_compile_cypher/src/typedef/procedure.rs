use std::{rc::Rc, cell::{RefCell,}, collections::HashMap};

use antlr_rust::lazy_static;

use crate::typedef::ExprTypeName;

use super::{ResultElementType, runtime_context::RuntimeContext, Record, ExprType, Entry, PropertyValue};

type FUNC=fn(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>);
type SIG_SPEC=Vec<(String,(i64,ResultElementType))>;

// 内建存储过程定义
#[derive(Clone)]
pub struct Procedure{
    pub name:String,
    pub function:FUNC,  //函数指针
    pub argument:SIG_SPEC, //<name, <index, type>>,函数所需参数
    pub result:SIG_SPEC, //<name, <index, type>>,函数返回结果
    pub read_only:bool,
    pub separate_txn:bool,
}

impl Default for Procedure{
    fn default() -> Self {
        Procedure::new("db.default".to_string(),Default_, vec![], vec![], true, false)
    }
}

impl Procedure {
    //procedure中返回是否包含给定的item
    pub fn contains_yield_item(&self,item:&String)->bool{
        for r in &self.result {
            if &r.0==item{
                return true;
            }
        }
        return false;
    }
    pub fn new(name:String,func:FUNC,args:SIG_SPEC,res:SIG_SPEC,ro:bool,st:bool)->Self{
        Procedure { name, function: func, argument: args, result: res, read_only: true, separate_txn:false }
    }
}

//获取顶点的所有labels
pub fn DbVertexLabels(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    let labels=rt.get_vertex_labels();
    for label in labels {
        let mut r=Record::default();
        let entry=Entry::Constant(PropertyValue::String(label));
        r.values.push(entry);
        records.push(Rc::new(RefCell::new(r)));
    }
}

//获取边的所有labels
pub fn DbEdgeLabels(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    let labels=rt.get_edge_labels();
    for label in labels {
        let mut r=Record::default();
        let entry=Entry::Constant(PropertyValue::String(label));
        r.values.push(entry);
        records.push(Rc::new(RefCell::new(r)));
    }
}

//获取顶点的schema
pub fn DbGetVertexSchema(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    assert!(args.len()==1,"expect one parameter.");
    assert!(args[0].get_type()==ExprTypeName::StringLiteral,"vertex type name should be string");
    let graph_schema=&rt.get_schema();
    let type_name=args[0].to_String();
    let vertex_schema=&graph_schema.nodes;
    let node=vertex_schema.get(&type_name);
    if node.is_none(){
        panic!("vertex type {:?} do not exist",type_name);
    }
    let node=node.unwrap();
    for base_node in &node.base_nodes {
        let mut r=Record::default();
        let str=base_node.to_string();
        let entry=Entry::Constant(PropertyValue::String(str));
        r.values.push(entry);
        records.push(Rc::new(RefCell::new(r)));
    }
}

//获取边的schema
pub fn DbGetEdgeSchema(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    assert!(args.len()==1,"expect one parameter.");
    assert!(args[0].get_type()==ExprTypeName::StringLiteral,"vertex type name should be string");
    let graph_schema=&rt.get_schema();
    let type_name=args[0].to_String();
    let edge_schema=&graph_schema.edges;
    let edge=edge_schema.get(&type_name);
    println!("type name:{:?}",type_name);
    if edge.is_none(){
        panic!("edge type {:?} do not exist",type_name);
    }
    let edge=edge.unwrap();
    for base_edge in &edge.base_edges {
        let mut r=Record::default();
        let str=base_edge.to_string();
        let entry=Entry::Constant(PropertyValue::String(str));
        r.values.push(entry);
        records.push(Rc::new(RefCell::new(r)));
    }
}

//添加索引
pub fn DbAddVertexIndex(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    assert!(args.len()==3,"expect 3 parameters:label_name, field_name, is_unique");
    assert!(args[0].get_type()==ExprTypeName::StringLiteral,"label_name type should be String");
    assert!(args[1].get_type()==ExprTypeName::StringLiteral,"field_name type should be String");
    assert!(args[2].get_type()==ExprTypeName::BoolLiteral,"is_unique type should be Boolean");

    let label_name=args[0].to_String();
    let field_name=args[1].to_String();
    let unique=args[2].to_bool();

    //println!("add index :{}.{},{}",label_name,field_name,unique);
    
    let res=rt.add_vertex_index(&label_name,&field_name,unique);
    if !res{
        panic!("fail to add index on {}.{}",label_name,field_name);
    }
    //设置schema中index标志
    // rt.update_schema(&label_name,&field_name,true);
}

//添加上所有索引
pub fn DbAddAllVertexIndex(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    // println!("????");
    let res=rt.add_all_vertex_index();
    if !res{
        panic!("fail to add index.");
    }
}


pub fn Default_(rt:&mut RuntimeContext,record:Rc<RefCell<Record>>,args:Vec<ExprType>,yield_items:Vec<String>,records:&mut Vec<Rc<RefCell<Record>>>){
    println!("Default Procedure!");
}

pub struct ProcedureTable{
    pub ptable:HashMap<String,Procedure>,
}

impl ProcedureTable {
    pub fn new()->Self{
        let mut p=ProcedureTable { ptable: Default::default() };
        p.register_standalone_funcs();
        p
    }
    pub fn register_standalone_funcs(&mut self){
        // for procedure in &global_procedures {
        //     self.ptable.insert(procedure.name.clone(), procedure.clone());
        // }
        //let temp=global_procedures[0];
        let len=global_procedures.len();
        for i in 0..len {
            let procedure=&global_procedures[i];
            self.ptable.insert(procedure.name.clone(), procedure.clone());
        }
    }
    pub fn get_procedure(&self,name:&String)->Option<Procedure>{
        let res=self.ptable.get(name);
        if res.is_none(){
            return None;
        }
        return Some(res.unwrap().clone());
    }
}

//初始化全局的procedures，并将其加入到global_ptable中
//存储过程名为小写,查找时不区分大小写
lazy_static!{
    pub static ref global_procedures:Vec<Procedure>=vec![Procedure::new("db.vertexlabels".to_string(),DbVertexLabels, vec![], vec![("label".to_string(),(0,ResultElementType::String))], true, false),
    
    Procedure::new("db.edgelabels".to_string(),DbEdgeLabels, vec![], vec![("label".to_string(),(0,ResultElementType::String))], true, false),

    Procedure::new("db.addindex".to_string(),DbAddVertexIndex, vec![("label_name".to_string(),(0,ResultElementType::String)),
    ("field_name".to_string(),(1,ResultElementType::String)),
    ("is_unique".to_string(),(2,ResultElementType::Boolean))], 
    vec![], false, true),

    Procedure::new("db.addallvertexindex".to_string(),DbAddAllVertexIndex, vec![], vec![], true, false),
    
    Procedure::new("db.getvertexschema".to_string(),DbGetVertexSchema, vec![("type name".to_string(),(0,ResultElementType::String))], vec![("schema".to_string(),(0,ResultElementType::String))], true, false),

    Procedure::new("db.getedgeschema".to_string(),DbGetEdgeSchema, vec![("type name".to_string(),(0,ResultElementType::String))], vec![("schema".to_string(),(0,ResultElementType::String))], true, false),
    ];

    pub static ref global_ptable:ProcedureTable={
        let mut p=ProcedureTable { ptable: Default::default() };
        p.register_standalone_funcs();
        p
    };
}

// pub(crate) static  global_ptable:OnceCell<ProcedureTable>=OnceCell::new();