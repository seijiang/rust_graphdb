use std::slice::Iter;
use std::f64::consts::E;
use std::vec::{IntoIter};
use std::ptr;
use chrono::{NaiveDateTime, NaiveDate};
use lmdb_rs::{DbFlags, EnvBuilder, Database, Cursor, Environment, ReadonlyTransaction, MdbError, DbHandle, Transaction};

use crate::typedef::{Type,runtime_context::RuntimeContext,NodeKey, NodeValue, Node, Property, PropertyType,PropertyValue, FinalNode};


// #[derive(Debug)]
// pub struct VertexIterator<'a>{
//     pub cursor:Result<Cursor<'a>,MdbError>,
// }

// impl Default for VertexIterator<'_>{
//     fn default() -> Self {
//         Self { cursor: Err(MdbError::Other(101, "cursor uninitialized".to_string())) }
//     }
// }

// impl<'a> VertexIterator<'a>{
//     pub fn new(cursor:Cursor<'a> )->Self{
//         VertexIterator{  cursor: Ok(cursor) }
//     }
//     pub fn next(&mut self)->bool{
//         if(self.is_valid()){
//             let res=self.cursor.as_mut().unwrap().to_next_item();
//             if(res.is_err()){
//                 return false;
//             }else{
//                 return true;
//             }
//         }else{
//             return false;
//         }
//     }
//     pub fn is_valid(&self)->bool{
//         self.cursor.is_ok()
//     }
//     pub fn get_key(&mut self)->NodeKey{
//         let key=&self.cursor.as_mut().unwrap().get_key::<Vec<u8>>().unwrap();
//         let node_key:NodeKey=bincode::deserialize(key).unwrap();
//         node_key
//     }
//     pub fn get_value(&mut self)->NodeValue{
//         let value=&self.cursor.as_mut().unwrap().get_value::<Vec<u8>>().unwrap();
//         let node_value:NodeValue=bincode::deserialize(&value).unwrap();
//         node_value
//     }
//     pub fn get_node(&mut self)->Node{
//         let key_=self.get_key();
//         let value_=self.get_value();
//         let mut node=Node::default();
//         node.labels=value_.labels.into_iter().collect::<Vec::<String>>();
//         for csv_property in &value_.properties{
//             let mut property=Property::default();
//             property.property_type=PropertyType::Value;
//             property.field=csv_property.0.clone();
//             property.value=PropertyValue::String(csv_property.1.0.clone());
//             node.properties.push(property);
//         }
//         return node;
//     }
// }

#[derive(Default,Debug,Clone)]
pub struct VertexIterator{
    pub curr_node:FinalNode,
    // pub vid:i64,//pgschema中导入的vertex_data的key
    pub valid:bool,
    pub cursor_index:i64,//在runtime_context里的位置
}

impl PartialEq for VertexIterator{
    fn eq(&self, other: &Self) -> bool {
        return ptr::eq(self, other);
    }
}
impl VertexIterator{
    pub fn initialize(&mut self,runtime_context:&mut RuntimeContext)->bool{
        let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        if cursor.to_first().is_ok(){
            let final_node=self.get_node(runtime_context).unwrap();
            self.curr_node=final_node;
            self.valid=true;
            return true;
        }
        self.valid=false;
        return false;
    }

        // let cursor=runtime_context.vertex_cursors[cursor_index as usize].expect("cursor open failed");
        // if cursor.item_count().unwrap()>0{
        //     let key:NodeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        //     let value:NodeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        //     let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: Self::extract_properties(&value)};
        //     return VertexIterator{ curr_node: final_node, vid: key.vid, cursor_index };
        // }
        // return VertexIterator::default();
    // }

    pub fn get_node(&self,runtime_context:&mut RuntimeContext)->Option<FinalNode>{
        let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        // if cursor.get_key::<&[u8]>().is_err(){return None;}
        let key:NodeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        let value:NodeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        let properties=Self::extract_properties(&value).clone();
        let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: properties};
        return Some(final_node);
    }

    pub fn next(&mut self,runtime_context:&mut RuntimeContext)->bool{
        let cursor=runtime_context.vertex_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        /////////////////////////
        // let key:NodeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        // let value:NodeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        // let properties=Self::extract_properties(&value).clone();
        // let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: properties};
        /// /////////////////////
        if cursor.to_next_item().is_err(){self.valid=false;return false;}
        /////////////////////////
        // let key:NodeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        // let value:NodeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        // let properties=Self::extract_properties(&value).clone();
        // let final_node=FinalNode{ vid: key.vid, labels: value.labels, properties: properties};
        // println!("iterator:{:?}",final_node);
        /// /////////////////////
        let final_node=self.get_node(runtime_context);
        self.curr_node=final_node.unwrap();
        return true;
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