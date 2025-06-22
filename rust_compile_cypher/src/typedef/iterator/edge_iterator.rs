use std::{vec::IntoIter, ptr, rc::Rc, cell::{RefCell, Ref}};

use chrono::{NaiveDateTime, NaiveDate};
use lmdb_rs::{DbHandle,DbFlags,Transaction,Database};


use crate::typedef::{Type,Relationship,runtime_context::{self, RuntimeContext}, LinkDirection, NodeKey, FinalRelationship, EdgeKey, EdgeValue, Property, PropertyType, PropertyValue, Node, NodeValue, FinalNode, VertexIterator, VertexEdgeKey, VertexEdgeValue};

#[derive(Debug,Clone,PartialEq)]
pub enum VertexEdgeType{
    IN,
    OUT,
    Never,
}
impl Default for VertexEdgeType{
    fn default() -> Self {
        VertexEdgeType::Never
    }
}
#[derive(Default,Debug,Clone)]
pub struct EdgeIterator{
    pub curr_relp:Option<FinalRelationship>,
    pub cursor_index:i64,
    pub valid:bool,
    pub vertex_edge_index:usize,//指向当前的源点的出边或入边迭代器的索引
    pub vertex_edge_type:VertexEdgeType,//指示目前的边迭代器是出边还是入边
}
impl PartialEq for EdgeIterator{
    fn eq(&self, other: &Self) -> bool {
        return ptr::eq(self, other);
    }
}
impl Relationship{
    pub fn initialize_iterator(&mut self,runtime_context:&mut RuntimeContext,start:Rc<RefCell<Node>>,neighbor:Rc<RefCell<Node>>)->bool{
        let cursor=runtime_context.edge_cursors[self.iterator.cursor_index as usize].as_mut().expect("cursor open failed");
        self.iterator.vertex_edge_index=0;
        match self.direction{
            LinkDirection::RightToLeft => {self.iterator.vertex_edge_type=VertexEdgeType::IN;},
            LinkDirection::LeftToRight => {self.iterator.vertex_edge_type=VertexEdgeType::OUT;},
            LinkDirection::NotSpecified => {self.iterator.vertex_edge_type=VertexEdgeType::IN;},
            LinkDirection::Never => {self.iterator.vertex_edge_type=VertexEdgeType::Never;},
        }
        self.iterator.valid=true;
        if cursor.to_first().is_ok(){
            if self.find_validate(runtime_context, start.clone(), neighbor.clone())!=None{
                return true;
            }
        }
        self.iterator.valid=false;
        return false;
    }

    pub fn find_validate(&mut self,runtime_context:&mut RuntimeContext,start:Rc<RefCell<Node>>,neighbor:Rc<RefCell<Node>>)->Option<FinalRelationship>{
        let src_vid=start.borrow().iterator.get_curr_node().vid;
        // let test_vid=start.borrow().iterator.get_curr_node().vid;
        // println!("edge it:{},{},{},{}",start.borrow().name,start.borrow().iterator.get_node(runtime_context).unwrap().print_to_string(),test_vid,start.borrow().iterator.get_curr_node().print_to_string());
        let cursor=runtime_context.edge_cursors[self.iterator.cursor_index as usize].as_mut().expect("cursor open failed");
        while(true){
            // let key:EdgeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
            match self.direction{
                LinkDirection::RightToLeft => {
                    let vertex_inedge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: src_vid }, is_src: false }).unwrap();
                    let vertex_inedge_nth=runtime_context.vertex_edge_db.item_iter(&vertex_inedge_key).unwrap().nth(self.iterator.vertex_edge_index);
                    if vertex_inedge_nth.is_none(){
                        self.iterator.valid=false;
                        self.iterator.vertex_edge_index=0;
                        return None;
                    }
                    else{
                        let vertex_inedge_value:VertexEdgeValue=bincode::deserialize(vertex_inedge_nth.unwrap().get_value()).unwrap();
                        let edge_db_key=bincode::serialize(&EdgeKey{ eid: vertex_inedge_value.eid, src_key: vertex_inedge_value.dst_key.clone(), dst_key: NodeKey{vid:src_vid} }).unwrap();
                        cursor.to_key(&edge_db_key).expect("edge to key error");
                        let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
                        let dst_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&NodeKey{vid:src_vid}).unwrap()).unwrap()).unwrap();
                        let src_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&vertex_inedge_value.dst_key.clone()).unwrap()).unwrap()).unwrap();
                        if self.validate( neighbor.clone(), src_value, &value, dst_value){
                            // let mut dst_cursor=runtime_context.vertex_cursors[neighbor.borrow().cursor_index as usize].as_mut().expect("open neighbor cursor failed");
                            // dst_cursor.to_key(&bincode::serialize(&vertex_inedge_value.dst_key.clone()).unwrap());
                            break;
                        }
                    }
                },
                LinkDirection::LeftToRight => {
                    let vertex_outedge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: src_vid }, is_src: true }).unwrap();
                    let vertex_outedge_nth=runtime_context.vertex_edge_db.item_iter(&vertex_outedge_key).unwrap().nth(self.iterator.vertex_edge_index);
                    if vertex_outedge_nth.is_none(){
                        self.iterator.valid=false;
                        self.iterator.vertex_edge_index=0;
                        return None;
                    }
                    else{
                        let vertex_outedge_value:VertexEdgeValue=bincode::deserialize(vertex_outedge_nth.unwrap().get_value()).unwrap();
                        let edge_db_key=bincode::serialize(&EdgeKey{ eid: vertex_outedge_value.eid, src_key: NodeKey{vid:src_vid}, dst_key: vertex_outedge_value.dst_key.clone() }).unwrap();
                        cursor.to_key(&edge_db_key).expect("edge to key error");
                        let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
                        let src_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&NodeKey{vid:src_vid}).unwrap()).unwrap()).unwrap();
                        let dst_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&vertex_outedge_value.dst_key.clone()).unwrap()).unwrap()).unwrap();
                        if self.validate( neighbor.clone(), src_value, &value, dst_value){
                            // let mut dst_cursor=runtime_context.vertex_cursors[neighbor.borrow().cursor_index as usize].as_mut().expect("open neighbor cursor failed");
                            // // println!("edge it dst1:{:?}",neighbor.borrow().iterator.get_node(runtime_context));
                            // // println!("edge it:{:?}",vertex_outedge_value.dst_key.clone());
                            // neighbor.borrow_mut().iterator.goto(runtime_context, vertex_outedge_value.dst_key.vid);
                            // println!("edge it dst2:{:?}",neighbor.borrow().iterator.get_node(runtime_context));
                            break;
                        }
                    }
                },
                LinkDirection::NotSpecified => {
                    if self.iterator.vertex_edge_type==VertexEdgeType::IN{
                        let vertex_inedge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: src_vid }, is_src: false }).unwrap();
                        let vertex_inedge_nth=runtime_context.vertex_edge_db.item_iter(&vertex_inedge_key).unwrap().nth(self.iterator.vertex_edge_index);
                        if !vertex_inedge_nth.is_none(){
                            let vertex_inedge_value:VertexEdgeValue=bincode::deserialize(vertex_inedge_nth.unwrap().get_value()).unwrap();
                            let edge_db_key=bincode::serialize(&EdgeKey{ eid: vertex_inedge_value.eid, src_key: vertex_inedge_value.dst_key.clone(), dst_key: NodeKey{vid:src_vid} }).unwrap();
                            cursor.to_key(&edge_db_key).expect("edge to key error");
                            let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
                            let dst_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&NodeKey{vid:src_vid}).unwrap()).unwrap()).unwrap();
                            let src_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&vertex_inedge_value.dst_key.clone()).unwrap()).unwrap()).unwrap();
                            if self.validate( neighbor.clone(), src_value, &value, dst_value){
                                // let mut dst_cursor=runtime_context.vertex_cursors[neighbor.borrow().cursor_index as usize].as_mut().expect("open neighbor cursor failed");
                                // dst_cursor.to_key(&bincode::serialize(&vertex_inedge_value.dst_key.clone()).unwrap());
                                break;
                            }
                        }
                        else{
                            self.iterator.vertex_edge_type=VertexEdgeType::OUT;
                            self.iterator.vertex_edge_index=0;
                        }
                    }
                    if self.iterator.vertex_edge_type==VertexEdgeType::OUT{
                        let vertex_outedge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: src_vid }, is_src: true }).unwrap();
                        let vertex_outedge_nth=runtime_context.vertex_edge_db.item_iter(&vertex_outedge_key).unwrap().nth(self.iterator.vertex_edge_index);
                        if vertex_outedge_nth.is_none(){
                            self.iterator.valid=false;
                            self.iterator.vertex_edge_index=0;
                            return None;
                        }
                        else{
                            let vertex_outedge_value:VertexEdgeValue=bincode::deserialize(vertex_outedge_nth.unwrap().get_value()).unwrap();
                            let edge_db_key=bincode::serialize(&EdgeKey{ eid: vertex_outedge_value.eid, src_key: NodeKey{vid:src_vid}, dst_key: vertex_outedge_value.dst_key.clone() }).unwrap();
                            cursor.to_key(&edge_db_key).expect("edge to key error");
                            let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
                            let src_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&NodeKey{vid:src_vid}).unwrap()).unwrap()).unwrap();
                            let dst_value:&NodeValue=&bincode::deserialize(runtime_context.vertex_db.get(&bincode::serialize(&vertex_outedge_value.dst_key.clone()).unwrap()).unwrap()).unwrap();
                            if self.validate( neighbor.clone(), src_value, &value, dst_value){
                                // let mut dst_cursor=runtime_context.vertex_cursors[neighbor.borrow().cursor_index as usize].as_mut().expect("open neighbor cursor failed");
                                // dst_cursor.to_key(&bincode::serialize(&vertex_outedge_value.dst_key.clone()).unwrap());
                                break;
                            }
                        }
                    }
                },
                LinkDirection::Never => todo!(),
            }
            self.iterator.vertex_edge_index+=1;
        }
        // let key:NodeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        // let value:NodeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        // let properties=
        let final_relp=self.get_relp(runtime_context).unwrap();
        self.iterator.curr_relp=Some(final_relp.clone());
        return Some(final_relp);
    }

    pub fn validate(&mut self,neighbor:Rc<RefCell<Node>>,src_value:&NodeValue,relp_value:&EdgeValue,dst_value:&NodeValue)->bool{
        match self.iterator.vertex_edge_type{
            VertexEdgeType::IN=>{
                if !self.relp_and_neighbor_validate(neighbor.clone(), relp_value, src_value){return false;}
            }
            VertexEdgeType::OUT=>{
                if !self.relp_and_neighbor_validate(neighbor.clone(), relp_value, dst_value){return false;}
            }
            VertexEdgeType::Never=>{todo!()}
        }
        // match direction{
        //     LinkDirection::RightToLeft => {
        //         // let node=start.borrow().iterator.get_node();
        //         if !self.relp_and_neighbor_validate(neighbor.clone(), relp_value, src_value){return false;}
        //     },
        //     LinkDirection::LeftToRight => {
        //         // let node=start.borrow().iterator.get_node();
        //         if !self.relp_and_neighbor_validate(neighbor.clone(), relp_value, dst_value){return false;}
        //     },
        //     LinkDirection::NotSpecified => {
        //         if self.relp_and_neighbor_validate(neighbor.clone(), relp_value, dst_value){return true;}
        //         if self.relp_and_neighbor_validate(neighbor.clone(), relp_value, src_value){return true;}
        //         return false;
        //     },
        //     LinkDirection::Never => todo!(),
        // }
        return true;
    }


    //判断边和邻居是否满足cypher的labels和properties限制
    pub fn relp_and_neighbor_validate(&mut self,neighbor:Rc<RefCell<Node>>,relp_value:&EdgeValue,neighbor_value:&NodeValue)->bool{
        if relp_value.labels.len()>1{todo!("more than one relp labels not implemented yet")}
        for label in &relp_value.labels{
            if !self.labels.is_empty()&&!self.labels.contains(label){return false;}
        }
        // for label in &self.labels{
        //     if !relp_value.labels.contains(label){return false;}
        // }
        let properties=Self::extract_properties(relp_value);
        for property in &self.properties{
            if !properties.contains(property){return false;}
        }
        for label in &neighbor.clone().borrow().labels{
            if !neighbor_value.labels.contains(label){return false;}
        }

        let properties=VertexIterator::extract_properties(neighbor_value);
        for property in &neighbor.clone().borrow().properties{
            if !properties.contains(property){return false;}
        }
        return true;
    }
    //从EdgeValue中提取出labels和properties
    pub fn extract_properties(value:&EdgeValue)->Vec<Property>{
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
    pub fn get_relp(&self,runtime_context:&mut RuntimeContext)->Option<FinalRelationship>{
        let cursor=runtime_context.edge_cursors[self.iterator.cursor_index as usize].as_mut().expect("cursor open failed");
        // if cursor.get_key::<&[u8]>().is_err(){self.iterator.valid=false;return None;}
        let key:EdgeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        let properties=Self::extract_properties(&value).clone();
        let final_relp=FinalRelationship{ labels: value.labels, properties: properties, eid: key.eid, start_vid: key.src_key.vid, neighbor_vid: key.dst_key.vid };
        return Some(final_relp);
    }

    pub fn get_curr_relp(&self)->Option<FinalRelationship>{
        return self.iterator.curr_relp.clone();
    }
    pub fn get_eid(&self)->i64{
        if self.iterator.curr_relp.is_some(){
            return self.iterator.curr_relp.as_ref().unwrap().eid;
        }
        else{return -1;}
    }
    pub fn get_src_id(&self,runtime_context:&mut RuntimeContext)->i64{
        return match self.iterator.vertex_edge_type{
            VertexEdgeType::IN => self.get_curr_relp().unwrap().neighbor_vid,
            VertexEdgeType::OUT => self.get_curr_relp().unwrap().start_vid,
            VertexEdgeType::Never => todo!(),
        }
        // return match direction{
        //     LinkDirection::RightToLeft => self.get_curr_relp().unwrap().neighbor_vid,
        //     LinkDirection::LeftToRight => self.get_curr_relp().unwrap().start_vid,
        //     LinkDirection::NotSpecified => todo!(),
        //     LinkDirection::Never => todo!(),
        // }
    }
    pub fn get_dst_id(&self,runtime_context:&mut RuntimeContext)->i64{
        return match self.iterator.vertex_edge_type{
            VertexEdgeType::IN => self.get_curr_relp().unwrap().start_vid,
            VertexEdgeType::OUT => self.get_curr_relp().unwrap().neighbor_vid,
            VertexEdgeType::Never => todo!(),
        }
        // return match direction{
        //     LinkDirection::RightToLeft => self.get_curr_relp().unwrap().start_vid,
        //     LinkDirection::LeftToRight => self.get_curr_relp().unwrap().neighbor_vid,
        //     LinkDirection::NotSpecified => todo!(),
        //     LinkDirection::Never => todo!(),
        // }
    }
    pub fn next(&mut self,runtime_context:&mut RuntimeContext,start:Rc<RefCell<Node>>,neighbor:Rc<RefCell<Node>>,link_direction:&LinkDirection)->bool{
        self.iterator.vertex_edge_index+=1;
        self.iterator.curr_relp=self.find_validate(runtime_context, start.clone(), neighbor.clone());
        return self.iterator.curr_relp!=None;
    }

    pub fn is_valid(&self,runtime_context:&mut RuntimeContext)->bool{
        return self.iterator.valid;
    }

    pub fn goto(&mut self,runtime_context:&mut RuntimeContext,src_vid:i64,eid:i64,dst_vid:i64){
        let edge_key=EdgeKey{src_key:NodeKey { vid: src_vid, },eid:eid,dst_key:NodeKey { vid: dst_vid }};
        let cursor=runtime_context.edge_cursors[self.iterator.cursor_index as usize].as_mut().expect("cursor open failed");
        cursor.to_key(&bincode::serialize(&edge_key).unwrap()).expect("edge cannot goto that eid");
        let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        let properties=Self::extract_properties(&value).clone();
        let final_relp=FinalRelationship{ labels: value.labels, properties: properties, eid: eid, start_vid: src_vid, neighbor_vid: dst_vid };
        self.iterator.curr_relp=Some(final_relp);
    }
}