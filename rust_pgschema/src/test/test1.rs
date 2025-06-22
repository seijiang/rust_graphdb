extern crate lmdb_rs;
use std::{fmt, collections::{HashMap, HashSet}};
use eq_float::{F64, F32};
use lmdb_rs::{DbFlags, EnvBuilder, ToMdbValue, MdbValue,FromMdbValue, core::DbAllowDups, DbHandle, Transaction, Database};
use serde::{Deserialize, Serialize};
use crate::{ast::{NodeKey,NodeValue,Type}, EdgeKey, EdgeValue, Node, VertexEdgeKey, VertexEdgeValue, PrimaryKey, VertexIndexKey, VertexIndexValue};
use chrono::{NaiveDateTime, NaiveDate};

impl fmt::Display for NodeValue {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Write strictly the first element into the supplied output
        // stream: `f`. Returns `fmt::Result` which indicates whether the
        // operation succeeded or failed. Note that `write!` uses syntax which
        // is very similar to `println!`.
        write!(f,"labels:\n\t");
        for label in &self.labels{
            write!(f,"{}  ",label);
        }
        write!(f,"\nproperties:\n");
        for prop in &self.properties{
            let mut type_="";
            match prop.1.1{
                Type::TypeInt=>{type_="int";}
                Type::TypeFloat=>{type_="float";}
                Type::TypeDate=>{type_="date";}
                Type::TypeDatetime=>{type_="datetime";}
                Type::TypeString=>{type_="string";}
                Type::TypeBool => {type_="bool"},
            }
            writeln!(f,"\tprop_name:{},  prop_value:{},  prop_type:{},  is_optional:{}",prop.0,prop.1.0,type_,prop.1.2);
        }
        Ok(())
        
    }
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

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct Property{
    pub field:String,
    pub value:PropertyValue,
    pub property_type:PropertyType,
    // value:data,
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct FinalNode{
    pub vid:i64,
    pub labels:HashSet<String>,
    pub properties:Vec<Property>,// e.g. {name:'Tom Hanks'}, {name:$name}
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct FinalRelationship{
    pub eid:i64,
    pub start_vid:i64,
    pub neighbor_vid:i64,
    pub labels:HashSet<String>,
    pub properties:Vec<Property>,
}

#[derive(Debug,Clone,PartialEq)]
pub enum FinalEntry{
    Constant(PropertyValue),
    FinalNode(FinalNode),
    FinalRelationship(FinalRelationship),
    Never,
}
impl Default for FinalEntry{
    fn default() -> Self {
        FinalEntry::Never
    }
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct FinalRecord{
    pub values:Vec<FinalEntry>,
}

pub fn extract_properties(value:&NodeValue)->Vec<Property>{
    let mut properties=Vec::<Property>::default();
    for csv_property in &value.properties{
        let mut property=Property::default();
        property.property_type=PropertyType::Value;
        property.field=csv_property.0.clone();
        match csv_property.1.1{
            Type::TypeString => property.value=PropertyValue::String(csv_property.1.0.clone()),
            Type::TypeInt => property.value=PropertyValue::Int64(csv_property.1.0.clone().parse::<i64>().unwrap()),
            Type::TypeBool => property.value=PropertyValue::Bool(csv_property.1.0.clone().parse::<bool>().unwrap()),
            Type::TypeFloat => property.value=PropertyValue::Double(eq_float::F64(csv_property.1.0.clone().parse::<f64>().unwrap())),
            Type::TypeDate => {
                NaiveDate::parse_from_str(&csv_property.1.0, "%Y-%m-%d").expect("invalid date");
                property.value=PropertyValue::String(csv_property.1.0.clone())
            }
            Type::TypeDatetime => {
                NaiveDateTime::parse_from_str(&csv_property.1.0, "%Y-%m-%d %H:%M:%S").expect("invalid datetime");
                property.value=PropertyValue::String(csv_property.1.0.clone())
            }
        }
        properties.push(property);
    }
    properties.sort_by(|a,b|a.field.cmp(&b.field));
    return properties;
}

pub fn test1()
{
    let data_path="lmdb_data/MovieDemo".to_string();
    let mut vertex_path=data_path.clone();
    vertex_path.push_str("/vertex_data");
    let mut edge_path=data_path.clone();
    edge_path.push_str("/edge_data");
    let vertex_edge_path=data_path.clone()+"/vertex_edge";
    let primary_to_vid_path=data_path.clone()+"/primary_to_vid";
    let index_data_path=data_path.clone()+"/index_data";
    let env = EnvBuilder::new().open(&vertex_path, 0o777).unwrap();
    let db_handle = env.get_default_db(DbFlags::empty()).unwrap();
    let txn = env.new_transaction().unwrap();
    let db = txn.bind(&db_handle);
    let mut cursor=db.new_cursor();
    cursor.as_mut().unwrap().to_first();
    let mut i=0;
    let mut record=FinalRecord::default();

    let key:NodeKey=bincode::deserialize(cursor.as_mut().unwrap().get_key().unwrap()).unwrap();
    let value:NodeValue=bincode::deserialize(cursor.as_mut().unwrap().get_value().unwrap()).unwrap();
    let properties=extract_properties(&value).clone();
    let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: properties};
    let entry=FinalEntry::FinalNode(final_node);
    record.values.push(entry);
    while cursor.as_mut().unwrap().to_next_item().is_ok() {
        let key:NodeKey=bincode::deserialize(cursor.as_mut().unwrap().get_key().unwrap()).unwrap();
        let value:NodeValue=bincode::deserialize(cursor.as_mut().unwrap().get_value().unwrap()).unwrap();
        let properties=extract_properties(&value).clone();
        let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: properties};
        let entry=FinalEntry::FinalNode(final_node);
        record.values.push(entry);
    }
    // for item in db.iter().unwrap(){
    //     i+=1;
    //     let key_:NodeKey=bincode::deserialize(&item.get_key::<Vec<u8>>()).unwrap();
    //     let value_:NodeValue=bincode::deserialize(&item.get_value::<Vec<u8>>()).unwrap();
    //     let properties=extract_properties(&value_).clone();
    //     let final_node=FinalNode{ vid: key_.vid, labels: value_.labels, properties: properties};
    //     let entry=FinalEntry::FinalNode(final_node);
    //     record.values.push(entry);
    //     // println!("{:?}",key_);
    //     // println!("{:?}",value_);
    // }
    println!("count:{}",i);

    // let env = EnvBuilder::new().open(&edge_path, 0o777).unwrap();
    // let db_handle = env.get_default_db(DbFlags::empty()).unwrap();
    // let reader = env.new_transaction().unwrap();
    // let db = reader.bind(&db_handle);
    // let mut i=0;
    // for item in db.iter().unwrap(){
    //     i+=1;
    //     let key_:EdgeKey=bincode::deserialize(item.get_key()).unwrap();
    //     let value_:EdgeValue=bincode::deserialize(item.get_value()).unwrap();
    //     println!("{:?}\n",key_);
    //     println!("{:?}\n",value_);
    // }
    // println!("{}\n",i);

    // let vertex_edge_env = EnvBuilder::new().open(&vertex_edge_path, 0o777).unwrap();
    // let vertex_edge_db_handle = vertex_edge_env.get_default_db(DbAllowDups).unwrap();
    // let vertex_edge_txn = vertex_edge_env.new_transaction().unwrap();
    // let vertex_edge_db = vertex_edge_txn.bind(&vertex_edge_db_handle);
    // let mut i=0;
    // // let src_key=VertexEdgeKey{ src_key: NodeKey { vid: 0 }, is_src: true };
    // // vertex_edge_db.item_iter(&bincode::serialize(&src_key).unwrap()).unwrap().nth(2);
    // for item in vertex_edge_db.iter().unwrap(){
    //     i+=1;
    //     let key_:VertexEdgeKey=bincode::deserialize(item.get_key()).unwrap();
    //     let value_:VertexEdgeValue=bincode::deserialize(item.get_value()).unwrap();
    //     println!("{:?}\n",key_);
    //     println!("{:?}\n",value_);
    // }
    // // for item in vertex_edge_db.iter().unwrap(){
    // //     i+=1;
    // //     let key_:VertexEdgeKey=bincode::deserialize(item.get_key()).unwrap();
    // //     let value_:VertexEdgeValue=bincode::deserialize(item.get_value()).unwrap();
    // //     println!("{:?}\n",key_);
    // //     println!("{:?}\n",value_);
    // // }
    // println!("{}\n",i);
    // let primary_to_vid_env=EnvBuilder::new().open(primary_to_vid_path.clone(), 0o777).unwrap();
    // let primary_to_vid_db_handle:DbHandle = primary_to_vid_env.get_default_db(DbFlags::empty()).unwrap();
    // let primary_to_vid_txn:Transaction = primary_to_vid_env.new_transaction().unwrap();
    // let primary_to_vid_db:Database=primary_to_vid_txn.bind(&primary_to_vid_db_handle);
    // i=0;
    // for item in primary_to_vid_db.iter().unwrap(){
    //     i+=1;
    //     let key_:PrimaryKey=bincode::deserialize(item.get_key()).unwrap();
    //     let value_:NodeKey=bincode::deserialize(item.get_value()).unwrap();
    //     println!("{:?}\n",key_);
    //     println!("{:?}\n",value_);
    // }
    // // let key=bincode::serialize(&NodeKey{ vid: 20 }).unwrap();
    // // let mut properties:HashMap<String,(String,Type,bool)>=Default::default();
    // // properties.insert("id".to_string(), ("20".to_string(),Type::TypeInt,false));
    // // properties.insert("name".to_string(), ("shiwonidie".to_string(),Type::TypeString,false));
    // // let mut labels=HashSet::<String>::default();
    // // labels.insert("Genre".to_string());
    // // let value=bincode::serialize(&NodeValue{ labels: labels, properties: properties }).unwrap();
    // // db.insert(&key, &value);

    // // i=0;
    // // cursor.as_mut().unwrap().to_first();
    // // // for mut item in &mut cursor{
    // // //     i+=1;
    // // //     let key_:NodeKey=bincode::deserialize(item.get_key().unwrap()).unwrap();
    // // //     let value_:NodeValue=bincode::deserialize(item.get_value().unwrap()).unwrap();
    // // //     println!("{}\n",key_.vid);
    // // //     println!("{}",value_);
    // // // }
    // // while(cursor.as_mut().unwrap().to_next_item().is_ok()){i+=1;}
    // // println!("count:{}",i);

    // // let mut cursor=db.new_cursor();
    // // cursor.as_mut().unwrap().to_first().expect("???");
    // // let key_:NodeKey=bincode::deserialize(cursor.as_mut().unwrap().get_key().unwrap()).unwrap();
    // // let value_:NodeValue=bincode::deserialize(cursor.as_mut().unwrap().get_value().unwrap()).unwrap();
    // // println!("{}\n",key_.vid);
    // // println!("{}",value_);
    // // i=0;
    // // // for mut item in &mut cursor{
    // // //     i+=1;
    // // //     let key_:NodeKey=bincode::deserialize(item.get_key().unwrap()).unwrap();
    // // //     let value_:NodeValue=bincode::deserialize(item.get_value().unwrap()).unwrap();
    // // //     println!("{}\n",key_.vid);
    // // //     println!("{}",value_);
    // // // }
    // // while(cursor.as_mut().unwrap().to_next_item().is_ok()){i+=1;}
    // // println!("count:{}",i);
    // let index_data_env=EnvBuilder::new().open(index_data_path.clone(), 0o777).unwrap();
    // let index_data_db_handle:DbHandle = index_data_env.get_default_db(DbFlags::empty()).unwrap();
    // let index_data_txn:Transaction = index_data_env.new_transaction().unwrap();
    // let index_data_db:Database=index_data_txn.bind(&index_data_db_handle);
    // i=0;
    // for item in index_data_db.iter().unwrap(){
    //     i+=1;
    //     let key_:VertexIndexKey=bincode::deserialize(item.get_key()).unwrap();
    //     let value_:VertexIndexValue=bincode::deserialize(item.get_value()).unwrap();
    //     println!("{:?}\n",key_);
    //     println!("{:?}\n",value_);
    // }
    // println!("{}",i);
}