use chrono::{NaiveDateTime, NaiveDate};

use crate::typedef::{FinalRelationship, runtime_context::RuntimeContext, VertexEdgeKey, NodeKey, Node, VertexEdgeValue, EdgeKey, EdgeValue, NodeValue, Property, PropertyType, PropertyValue, Type};



#[derive(Default,Debug,Clone)]
pub struct InEdgeIterator{
    pub curr_relp:Option<FinalRelationship>,
    pub cursor_index:usize,
    pub valid:bool,
    pub start_id:i64,
    pub vertex_edge_index:usize,//指向当前的源点的出边或入边迭代器的索引
    pub curr_edge_key:EdgeKey,
}

impl InEdgeIterator{
    pub fn initialize(&mut self,start_id:i64,cursor_index:usize,rt:&mut RuntimeContext)->bool{
        self.cursor_index=cursor_index;
        let cursor=rt.edge_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        self.vertex_edge_index=0;
        self.valid=true;
        self.start_id=start_id;
        if cursor.to_first().is_ok(){
            if self.find_validate(rt)!=None{
                return true;
            }
        }   
        self.valid=false;
        return false;
    }

    pub fn find_validate(&mut self,rt:&mut RuntimeContext)->Option<FinalRelationship>{
        let vertex_outedge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: self.start_id }, is_src: false }).unwrap();
        let vertex_outedge_nth=rt.vertex_edge_db.item_iter(&vertex_outedge_key).unwrap().nth(self.vertex_edge_index);
        if vertex_outedge_nth.is_none(){
            self.valid=false;
            self.vertex_edge_index=0;
            return None;
        }else{
            let cursor=rt.edge_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
            let vertex_outedge_value:VertexEdgeValue=bincode::deserialize(vertex_outedge_nth.unwrap().get_value()).unwrap();
            // //test
            // println!("vertex_outedge_value : {:?}",vertex_outedge_value);

            let edge_key=EdgeKey{ eid: vertex_outedge_value.eid, src_key: vertex_outedge_value.dst_key.clone(), dst_key: NodeKey{vid:self.start_id} };
            let edge_db_key=bincode::serialize(&edge_key).unwrap();
            cursor.to_key(&edge_db_key).expect("edge to key error");
            self.curr_edge_key=edge_key;
            let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
            let src_value:&NodeValue=&bincode::deserialize(rt.vertex_db.get(&bincode::serialize(&NodeKey{vid:self.start_id}).unwrap()).unwrap()).unwrap();
            let dst_value:&NodeValue=&bincode::deserialize(rt.vertex_db.get(&bincode::serialize(&vertex_outedge_value.dst_key.clone()).unwrap()).unwrap()).unwrap();

        }
        let final_relp=self.get_relp(rt).unwrap();
        self.curr_relp=Some(final_relp.clone());
        return Some(final_relp);
    }
    pub fn get_relp(&self,runtime_context:&mut RuntimeContext)->Option<FinalRelationship>{
        let cursor=runtime_context.edge_cursors[self.cursor_index as usize].as_mut().expect("cursor open failed");
        // if cursor.get_key::<&[u8]>().is_err(){self.iterator.valid=false;return None;}
        let key:EdgeKey=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        let value:EdgeValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        let properties=Self::extract_properties(&value).clone();
        let final_relp=FinalRelationship{ labels: value.labels, properties: properties, eid: key.eid, start_vid: key.src_key.vid, neighbor_vid: key.dst_key.vid };
        return Some(final_relp);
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

    pub fn next(&mut self,rt:&mut RuntimeContext)->Option<FinalRelationship>{
        self.vertex_edge_index+=1;
        let final_relp=self.find_validate(rt);
        self.curr_relp=final_relp.clone();
        return final_relp;
    }

    pub fn is_valid(&self)->bool{
        return self.valid;
    }

    pub fn get_eid(&self)->i64{
        if self.is_valid(){
            return self.curr_relp.as_ref().unwrap().eid.clone();
        }else{
            return -1;
        }
    }

    pub fn get_neighbor(&self)->i64{
        if self.is_valid(){
            return self.curr_relp.as_ref().unwrap().start_vid.clone();
        }else{
            return -1;
        }
    }
}