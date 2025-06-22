use std::fs::File;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize,Clone)]
pub struct vertex{
    pub type_name:String,
    pub path:String,
    pub columns:Vec<String>,
    pub header:i32,
    pub primary:String
}

#[derive(Debug, Serialize, Deserialize,Clone)]
pub struct edge{
    pub type_name:String,
    pub path:String,
    pub columns:Vec<String>,
    pub header:i32,
    pub src_type_name:String,
    pub dst_type_name:String
}

#[derive(Debug, Serialize, Deserialize,Clone)]
pub struct Files{
    pub graph_name:String,
    pub schema:String,
    pub delimiter:String,
    pub vertexs:Vec<vertex>,
    pub edges:Vec<edge>,
}

// fn read_json(json_path:&str)->Vec<(String,String)>{
pub fn read_json(json_path:&str)->Files{
   // println!("{}",json_path);
    let f = File::open(json_path).unwrap();
    let v: Files = serde_json::from_reader(f).unwrap();
    return v;
}