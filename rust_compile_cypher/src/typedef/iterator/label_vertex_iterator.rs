use std::collections::HashSet;
use std::slice::Iter;
use std::f64::consts::E;
use std::vec::{IntoIter};
use std::ptr;
use chrono::{NaiveDateTime, NaiveDate};
use lmdb_rs::{DbFlags, EnvBuilder, Database, Cursor, Environment, ReadonlyTransaction, MdbError, DbHandle, Transaction};

use crate::typedef::{Type,runtime_context::RuntimeContext,NodeKey, NodeValue, Node, Property, PropertyType,PropertyValue, FinalNode};


#[derive(Default,Debug,Clone)]
pub struct LabelVertexIterator{
    pub curr_node:FinalNode,
    // pub vid:i64,//pgschema中导入的vertex_data的key
    pub cursor_index:i64,//在runtime_context里的位置
    pub labels:HashSet<String>,
    pub valid:bool,
}

impl PartialEq for LabelVertexIterator{
    fn eq(&self, other: &Self) -> bool {
        return ptr::eq(self, other);
    }
}
impl LabelVertexIterator{
    pub fn initialize(&mut self,runtime_context:&mut RuntimeContext)->bool{
        let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        if cursor.to_first().is_err(){return false;}
        loop{
            let node=self.get_node(runtime_context);
            let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
            //若值的标签集是查询的标签集的超集，则该记录合法.
            if *(&node.as_ref().unwrap().labels.is_superset(&self.labels)){
                // println!("node in label iter:{:?}",node);
                self.curr_node=node.unwrap();
                self.valid=true;
                return true;
            }
            if(cursor.to_next_item().is_err()){
                self.valid=false;
                return  false;
            }
        }
        return false;
    }
    pub fn new(labels:HashSet<String>,cursor_index:i64)->Self{
        LabelVertexIterator{
            curr_node:Default::default(),
            labels,
            cursor_index,
            valid:false,
        }
    }
    pub fn get_node(&self,runtime_context:&mut RuntimeContext)->Option<FinalNode>{
        let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        if cursor.get_key::<&[u8]>().is_err(){return None;}
        let key:NodeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        let value:NodeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        let properties=Self::extract_properties(&value).clone();
        let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: properties};
        return Some(final_node);
    }

    pub fn next(&mut self,runtime_context:&mut RuntimeContext)->bool{
        // println!("it labels:{:?}",&self.labels);
        loop{
            let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
            if(cursor.to_next_item().is_err()){
                self.valid=false;
                return  false;
            }
            let node=self.get_node(runtime_context);
            //若值的标签集是查询的标签集的超集，则该记录合法.
            if *(&node.as_ref().unwrap().labels.is_superset(&self.labels)){
                //println!("cursor node label:{:?}-cypher node label:{:?}.",&node.as_ref().unwrap().labels,&self.labels);
                self.curr_node=node.clone().unwrap();
                self.valid=true;
                return true;
            }
        }
        return false;
    }

    //从NodeValue中提取出properties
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
    // pub fn next_n(&mut self,n:i64)->Option<Node>{
    //     self.index+=n;
    //     self.it.as_mut().unwrap().advance_by(n);
    //     return self.get_node();
    // }
    pub fn is_valid(&self,runtime_context:&mut RuntimeContext)->bool{
        // let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        
        // let curosr=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut();
        // if(curosr.is_ok()){
        //     let node=self.get_node(runtime_context);
        //     //若值的标签集是查询的标签集的超集，则该记录合法.
        //     if *(&node.as_ref().unwrap().labels.is_superset(&self.labels)){
        //         return true;
        //     }
        // }
        // return false;
        return self.valid;
    }

    //返回迭代器剩下的元素数量
    // pub fn count(&self)->usize{
    //     return self.it.as_ref().unwrap().as_slice().len();
    // }
    //返回指向指定的key的node
    //todo:应该使用游标来实现
    pub fn goto(&mut self,vid:i64,runtime_context:&mut RuntimeContext)->bool{
        let mut cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        let key=bincode::serialize(&NodeKey{vid:vid}).unwrap();
        if cursor.to_key(&key).is_err(){return false;}
        self.curr_node=self.get_node(runtime_context).unwrap();
        return true;
    }

    // pub fn reset(&mut self){
    //     self.it.as_mut().unwrap().
    // }

}