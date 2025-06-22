//先实现一个简单的索引迭代器
//索引的key为相应的值加上index value中最后一个vid
//唯一性索引：key:property value,value:vid
//聚簇索引：key:property value + value中最后vid的值，value：vid、vid、...



use lmdb_rs::{Cursor, MdbError, core::MdbResult, MdbValue, ToMdbValue, EnvBuilder, Database, DbHandle, DbFlags, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::typedef::{PropertyValue, runtime_context::RuntimeContext, FinalNode, VertexIndexValue, VertexIndexKey};



#[derive(Debug,Clone)]
pub struct VertexIndexIterator{
    pub vid:i64,
    // pub cursor:Result<Cursor<'c>,MdbError>,
    pub unique:bool,
    pub iv:VertexIndexValue,//当前迭代器指向的iv，
    pub pos:usize,//当前vid在值中的位置
    pub valid:bool,
    pub key_end:VertexIndexKey,
    pub curr_key:VertexIndexKey,
    pub label:String, //指明了是哪个标签节点的迭代器
    pub field:String, //指明了是哪个字段的索引迭代器
    pub cursor_index:usize, //指明了runtime中迭代器的索引
}

//todo:修改迭代器的索引
impl Default for VertexIndexIterator{
    fn default() -> Self {
        //cursor: Err(MdbError::Other(101, "cursor uninitialized".to_string())),
        Self {  vid:0, unique: false, iv: Default::default(), pos: 0, valid: false, key_end:  Default::default(), curr_key:  Default::default(),label:Default::default(), field:  Default::default(), cursor_index: 0}
    }
}

impl VertexIndexIterator{
    pub fn new(label:&String,field_name:&String,key_start:&PropertyValue,key_end:&PropertyValue,unique:bool)->Self{
        let mut vit:VertexIndexIterator=Default::default();  
        vit.label=label.clone();
        vit.curr_key.field_data=key_start.all_type_to_string().clone();
        vit.curr_key.label=label.clone();
        vit.curr_key.field_name=field_name.clone();
        vit.curr_key.vid=0;

        vit.key_end.field_data=key_end.all_type_to_string().clone();
        vit.key_end.label=label.clone();
        vit.key_end.field_name=field_name.clone();
        vit.key_end.vid=0;
        return vit;
    }

    pub fn initialize(&mut self,rt:&mut RuntimeContext)->bool{
        let key=self.curr_key.clone();
        let key=bincode::serialize(&key).unwrap();
        let mut cursor=rt.idx_cursors.get_mut(self.cursor_index).unwrap();
        cursor.as_mut().unwrap().to_gte_key(&key);
        self.valid=false;
        if(cursor.is_ok()){
            let mut cursor=rt.idx_cursors.get_mut(self.cursor_index).unwrap();
            let key=cursor.as_mut().unwrap().get_key::<Vec<u8>>();
            if(key.is_ok() && self.curr_key.field_data==self.get_key(rt).field_data){
                self.load_content_from_it(rt);
                return true;
            }
        }
        return false;
    }

    pub fn next(&mut self,rt:&mut RuntimeContext)->i64{
        //不是唯一索引,则移动iv中vid位置
        if(!self.unique && self.pos<self.iv.count-1){
            self.pos+=1;
            self.vid=self.iv.get_vid_by_index(self.pos);
            return self.vid;
        }
        self.valid=false;
        let mut cursor=rt.idx_cursors.get_mut(self.cursor_index).unwrap();
        //移动到下一个index key
        cursor.as_mut().unwrap().to_next_item();
        if(cursor.is_err() || self.key_out_of_range()){
            return -1;
        }
        println!("vertex index it:{:?}",self.get_key(rt));
        self.load_content_from_it(rt);
        return -1;
    }
    pub fn is_valid(&self)->bool{
        return self.valid;
    }
    pub fn get_key(&self,rt:&mut RuntimeContext)->VertexIndexKey{
        let mut cursor=rt.idx_cursors.get_mut(self.cursor_index).unwrap();
        let key=cursor.as_mut().unwrap().get_key::<Vec<u8>>().unwrap();
        let node_key:VertexIndexKey=bincode::deserialize(&key).unwrap();
        node_key
    }
    pub fn get_value(&self,rt:&mut RuntimeContext)->VertexIndexValue{
        let mut cursor=rt.idx_cursors.get_mut(self.cursor_index).unwrap();
        let value=cursor.as_mut().unwrap().get_value::<Vec<u8>>().unwrap();
        let viv:VertexIndexValue=bincode::deserialize(&value).unwrap();
        viv
    }
    //todo：如何判定
    pub fn key_out_of_range(&self)->bool{
        if(self.key_end.is_empty()){
            return false;
        }
        return self.greater_key(&self.curr_key, &self.key_end);
    }

    pub fn load_content_from_it(&mut self,rt:&mut RuntimeContext){
        self.valid=true;
        self.pos=0;
        self.curr_key=self.get_key(rt);
        self.iv=self.get_value(rt);
        if(!self.unique){
            self.vid=self.iv.get_vid_by_index(self.pos);
        }else{
            self.vid=self.iv.get_vid_by_index(0);
        }   
    }
    pub fn greater_key(&self,k1:&VertexIndexKey,k2:&VertexIndexKey)->bool{
        if self.unique{
            return k1.field_data>k2.field_data;
        }else{
            return  k1.vid>=k2.vid || !(k1.label==k2.label) || !(k1.field_name==k2.field_name);
        }   
    }
}

// pub fn vertex_index_to_mdb_value(vi:&VertexIndexKey)->MdbValue{
//     let temp=bincode::serialize(vi).unwrap();
//     temp.to_mdb_value()
// }