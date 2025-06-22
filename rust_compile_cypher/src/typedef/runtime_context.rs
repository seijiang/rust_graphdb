use std::{collections::{HashMap, HashSet}, iter::Map, time::Duration};

use lmdb_rs::core::*;
use crate::typedef::{VertexIndexKey, VertexIndexValue};

use super::{ResultSetInfo,PropertyValue, SchemaGraph, NodeValue, Property, Type, PrimaryKey, NodeKey, EdgeKey, EdgeValue, VertexEdgeKey, VertexEdgeValue, VertexIterator, SymbolTable};

pub struct ParamTab(pub HashMap<String, PropertyValue>);

// #[derive(Debug)]
// pub struct RuntimeContext<'a>{
//     pub database: &'a mut Database<'a>,
//     pub result_info:ResultSetInfo,
// }
// #[derive(Debug)]
// pub struct RuntimeContext{
//     pub database_path:String,
//     pub result_info:ResultSetInfo,
// }
unsafe impl Sync for RuntimeContext<'_>{}
#[derive(Debug)]
pub struct RuntimeContext<'txn>{
    pub schema_db:&'txn Database<'txn>,
    pub result_info:ResultSetInfo,
    pub vertex_db:&'txn Database<'txn>,
    pub edge_db:&'txn Database<'txn>,
    pub idx_db:&'txn Database<'txn>,
    pub primary_to_vid_db:&'txn Database<'txn>,
    pub vertex_edge_db:&'txn Database<'txn>,
    pub vertex_cursors:Vec<Result<Cursor<'txn>,MdbError>>,
    pub edge_cursors:Vec<Result<Cursor<'txn>,MdbError>>,
    pub idx_cursors:Vec<Result<Cursor<'txn>,MdbError>>,
    pub max_vid:i64,
    pub max_eid:i64,
    //对每个part存储出现的边的eid,保证每个part中每次consume边只出现一次
    pub visited_edges_map:HashMap<i64,HashSet<i64>>,//key为symbol_table的id,value为Edgekey的hashset
    pub updateop_has_grandpa:HashMap<String,bool>,//判断cypher中的op节点是否没有祖先(create,delete,merge,set,remove),从而判断是否需要自己添加record
    pub created_vertex:i64,
    pub created_edge:i64,
    pub deleted_vertex:i64,
    pub deleted_edge:i64,
    pub seted_properties:i64,
    pub is_union_all:bool,
    pub path_unique:bool,
    pub execution_complete_time:Duration,
}

//对于schema,假定typename和labels集合一一对应,即相同的labels集合不会有多个typename
impl<'txn> RuntimeContext<'txn>{
    // pub fn init(&mut self,v_cursor_num:i64){
    //     for i in 0..v_cursor_num{
    //         let db_handle:DbHandle = self.vertex_env.get_default_db(DbFlags::empty()).unwrap();
    //         let mut txn:Transaction = self.vertex_env.new_transaction().unwrap();
    //         let mut db:Database=txn.bind(&db_handle);
    //         self.vertex_cursors.push(db.new_cursor());
    //     }
    // }
    pub fn get_schema(&self)->SchemaGraph{
        for schema in self.schema_db.iter().unwrap(){
            let graph:SchemaGraph=bincode::deserialize(schema.get_value()).unwrap();
            return graph;
        }
        return SchemaGraph::default();
    }

    // pub fn update_schema(&mut self,label_name:&String,field_name:&String,is_vertex:bool){
    //     let db_handle:DbHandle = self.schema_env.get_default_db(DbFlags::empty()).unwrap();
    //     let mut txn:Transaction = self.schema_env.new_transaction().unwrap();
    //     let mut db:Database=txn.bind(&db_handle);
    //     for schema in db.iter().unwrap(){
    //         let key:Vec<u8>=schema.get_key();
    //         let mut graph:SchemaGraph=bincode::deserialize(schema.get_value()).unwrap();
    //         if is_vertex{
    //             for node in &mut graph.nodes {
    //                 for base_node in &mut node.1.base_nodes {
    //                     let mut property=base_node.properties.get_mut(field_name);
    //                     if base_node.labels.contains(label_name) && property.is_some(){
    //                         //设置property中索引标志位
    //                         property.as_mut().unwrap().2=true;
    //                     }
    //                 }
    //             }
    //         }
    //         let value_for_mdb:Vec<u8> = bincode::serialize(&graph).unwrap();
    //         db.set(&key, &value_for_mdb);
    //     }
    //     txn.commit();
    // }

    pub fn get_vertex_labels(&self)->HashSet<String>{
        let mut res:HashSet<String>=Default::default();
        let schema_graph=self.get_schema();
        for node in &schema_graph.nodes {
            for base_node in &node.1.base_nodes {
                res.extend(base_node.labels.clone().into_iter());
            }
        }
        return res;
    }

    pub fn get_edge_labels(&self)->HashSet<String>{
        let mut res:HashSet<String>=Default::default();
        let schema_graph=self.get_schema();
        for edge in &schema_graph.edges {
            for base_edge in &edge.1.base_edges {
                res.extend(base_edge.mid_node.labels.clone().into_iter());
            }
        }
        return res;
    }

    //依次为所有节点在各个字段上添加索引
    pub fn add_all_vertex_index(&mut self)->bool{
        let mut res:HashSet<String>=Default::default();
        let schema_graph=self.get_schema();
        for node in &schema_graph.nodes {
            for base_node in &node.1.base_nodes {
                //todo:
                // self.add_vertex_index(base_node.labels, field_name, unique)
                //目前为单label
                let mut label=Default::default();
                for l in &base_node.labels {
                    label=l.clone();
                    break;
                }
                if label=="Person"{
                    for property in &base_node.properties {
                        let res=self.add_vertex_index(&label, property.0, false);
                        if !res{
                            return false;
                        }
                    }
                }
                break;
            }
        }
        return true;
    }
    
    //为包含label的顶点在field name上添加索引
    pub fn add_vertex_index(&mut self,label_name:&String,field_name:&String,unique:bool)->bool{
        //获取所有包含label的record，将其属性值和vid加入到map中
        let mut idx_map:HashMap<String,HashSet<i64>>=Default::default();
        let mut cursor=self.vertex_cursors[0].as_mut();
        cursor.as_mut().unwrap().to_first();
        let key:NodeKey=bincode::deserialize(cursor.as_mut().unwrap().get_key().unwrap()).unwrap();
        let value:NodeValue=bincode::deserialize(cursor.as_mut().unwrap().get_value().unwrap()).unwrap();
        if value.labels.contains(label_name){
            let properties=VertexIterator::extract_properties(&value).clone();
            for property in properties {
                if &property.field==field_name{
                    //idx_map.insert(property.value.print_to_string(), key.vid);
                    let mut ids=idx_map.get_mut(&property.value.all_type_to_string());
                    if ids.is_none(){
                        let mut set=HashSet::<i64>::new();
                        set.insert(key.vid);
                        idx_map.insert(property.value.all_type_to_string().clone(), set);
                    }else{
                        ids.unwrap().insert(key.vid);
                    }
                }
            }
        }
        while cursor.as_mut().unwrap().to_next_item().is_ok() {
            let key:NodeKey=bincode::deserialize(cursor.as_mut().unwrap().get_key().unwrap()).unwrap();
            let value:NodeValue=bincode::deserialize(cursor.as_mut().unwrap().get_value().unwrap()).unwrap();
            if value.labels.contains(label_name){
                let properties=VertexIterator::extract_properties(&value).clone();
                for property in properties {
                    if &property.field==field_name{
                        //idx_map.insert(property.value.print_to_string(), key.vid);
                        let mut ids=idx_map.get_mut(&property.value.all_type_to_string());
                        if ids.is_none(){
                            let mut set=HashSet::<i64>::new();
                            set.insert(key.vid);
                            //println!("property value:{:?}",property.value.get_string());
                            idx_map.insert(property.value.all_type_to_string().clone(), set);
                        }else{
                            ids.unwrap().insert(key.vid);
                        }
                    }
                }
            }
        }
        //遍历map，将所有kv加入到索引数据库中
        for temp in idx_map {
            let mut idx_key=VertexIndexKey{ label:label_name.clone(),field_name:field_name.clone(),field_data: temp.0, vid:-1 };
            let mut idx_value=VertexIndexValue{ count: 0, vids: Default::default() };
            for vid in &temp.1 {
                idx_value.vids.push(*vid);   
            }
            idx_key.vid=*idx_value.vids.last().unwrap();
            idx_value.count=idx_value.vids.len();
            let key_for_mdb: Vec<u8> = bincode::serialize(&idx_key).unwrap();
			let value_for_mdb:Vec<u8>=bincode::serialize(&idx_value).unwrap();
            // println!("idx key:{:?},idx value:{:?}",idx_key,idx_value);
            self.idx_db.insert(&key_for_mdb, &value_for_mdb);
        }
        return true;
    }

    pub fn initialize(& mut self){
        let mut updateop_has_grandpa:HashMap<String,bool>=Default::default();
        updateop_has_grandpa.insert("create".to_string(), true);
        updateop_has_grandpa.insert("delete".to_string(), true);
        updateop_has_grandpa.insert("set".to_string(), true);
        updateop_has_grandpa.insert("remove".to_string(), true);
        updateop_has_grandpa.insert("merge".to_string(), true);
        self.updateop_has_grandpa=updateop_has_grandpa;
        let max_vid_primary=PrimaryKey{ type_name: "max_vid".to_string(), primary_id:"".to_string() };
        let max_vid:NodeKey=bincode::deserialize(&self.primary_to_vid_db.get::<Vec<u8>>(&bincode::serialize(&max_vid_primary).unwrap()).unwrap()).unwrap();
        self.max_vid=max_vid.vid;
        let max_eid_primary=PrimaryKey{ type_name: "max_eid".to_string(), primary_id:"".to_string() };
        let max_eid:NodeKey=bincode::deserialize(&self.primary_to_vid_db.get::<Vec<u8>>(&bincode::serialize(&max_eid_primary).unwrap()).unwrap()).unwrap();
        self.max_eid=max_eid.vid;
    }

    pub fn update_max_vid(&mut self,new_vid:i64){
        let max_vid_primary=PrimaryKey{ type_name: "max_vid".to_string(), primary_id:"".to_string() };
        self.primary_to_vid_db.set(&bincode::serialize(&max_vid_primary).unwrap(), &bincode::serialize(&NodeKey{vid:new_vid}).unwrap()).expect("更新max vid失败");
        self.max_vid=new_vid;
    }

    pub fn update_max_eid(&mut self,new_eid:i64){
        let max_eid_primary=PrimaryKey{ type_name: "max_eid".to_string(), primary_id:"".to_string() };
        self.primary_to_vid_db.set(&bincode::serialize(&max_eid_primary).unwrap(), &bincode::serialize(&NodeKey{vid:new_eid}).unwrap()).expect("更新max eid失败");
        self.max_eid=new_eid;
    }
    pub fn update_vertex_cursors(&mut self){
        for i in 0..self.vertex_cursors.len(){
            let vid:i64=self.vertex_cursors[i].as_mut().unwrap().get_key().unwrap();
            // self.vertex_cursors[i]=self.vertex_db.new_cursor();
            self.vertex_cursors[i].as_mut().unwrap().to_key(&vid);
            let mut cursor=self.vertex_db.new_cursor();
            cursor.as_mut().unwrap().to_key(&vid);
            // self.vertex_cursors.push(cursor);
            // self.vertex_cursors.push(cursor);
        }
    }

    //根据vid和prop_name找到该点这个prop_name的prop_type
    pub fn get_vertex_prop_type(&self,vid:i64,prop_name:&String)->Type{
        let node_key_mdb=bincode::serialize(&NodeKey{vid:vid}).unwrap();
        let node_value_mdb:Vec<u8>=self.vertex_db.get::<Vec<u8>>(&node_key_mdb).expect(&format!("vid {} not exists",vid));
        let mut node_value:NodeValue=bincode::deserialize(&node_value_mdb).unwrap();
        return node_value.properties.get(prop_name).expect(&format!("prop_name for vid {} not exists",vid)).1.clone();
    }

    //根据sid,eid,nid和prop_name找到该点这个prop_name的prop_type
    pub fn get_edge_prop_type(&self,sid:i64,eid:i64,nid:i64,prop_name:&String)->Type{
        let edge_key_mdb=bincode::serialize(&EdgeKey{src_key:NodeKey { vid: sid },eid:eid,dst_key:NodeKey { vid: nid }}).unwrap();
        let edge_value_mdb:Vec<u8>=self.edge_db.get::<Vec<u8>>(&edge_key_mdb).expect(&format!("triplet {},{},{} not exists",sid,eid,nid));
        let mut edge_value:EdgeValue=bincode::deserialize(&edge_value_mdb).unwrap();
        return edge_value.properties.get(prop_name).expect(&format!("prop_name for triplet {},{},{} not exists",sid,eid,nid)).1.clone();
    }

    pub fn judge_type_match(&self,type_:&Type,prop_value:&PropertyValue)->bool{
        return match type_{
            Type::TypeString => prop_value.is_string()||prop_value.is_variable()||prop_value.is_parameter(),
            Type::TypeInt => prop_value.is_integer(),
            Type::TypeBool=>prop_value.is_bool(),
            Type::TypeFloat => prop_value.is_real(),
            Type::TypeDate => prop_value.is_date(),
            Type::TypeDatetime => prop_value.is_datetime(),
        }
    }

    //假定typename和labels集合一一对应,即相同的labels集合不会有多个typename
    pub fn find_node_typename(&self,labels:&Vec<String>)->Option<String>{
        for node_schema in self.get_schema().nodes{
            //对于每个typename对应的base_nodes,目前默认只有一个base_node
            let mut type_name=&node_schema.0;
            if(node_schema.1.base_nodes.len()>1){todo!("one typename several basenodes not implemented yet")}
            let schema_labels=&node_schema.1.base_nodes[0].labels;
            if schema_labels.len()!=labels.len(){continue;}
            if schema_labels.iter().filter(|&u| !labels.contains(u))
                .collect::<Vec<_>>().len()!=0{continue;}
            else {return Some(type_name.clone());}
        }
        return None;
    }

    pub fn find_primary_key_name(&self,vid:i64)->String{
        let value=self.vertex_db.get::<Vec<u8>>(&bincode::serialize(&NodeKey{vid:vid}).unwrap());
        if value.is_ok(){
            //找到该点的typename和primary key,删除primary_to_vid_db里的值
            let node_value:NodeValue=bincode::deserialize(&value.unwrap()).unwrap();
            let type_name=self.find_node_typename(&node_value.labels.clone().into_iter().collect::<Vec<String>>()).unwrap();
            for property in &node_value.properties{
                if self.get_schema().nodes.get(&type_name).expect(&format!("typename {} does not exist in schema",type_name)).base_nodes[0].properties.get(property.0).unwrap().2{
                    return property.0.to_string();
                }
            }
        }
        return String::default();
    }

    pub fn find_edge_typename(&self,labels:&Vec<String>)->Option<String>{
        for edge_schema in self.get_schema().edges{
            //对于每个typename对应的base_edges,目前默认只有一个base_edge
            let mut type_name=&edge_schema.0;
            if(edge_schema.1.base_edges.len()>1){todo!("one typename several baseedges not implemented yet")}
            let schema_labels=&edge_schema.1.base_edges[0].mid_node.labels;
            if schema_labels.len()!=labels.len(){continue;}
            if schema_labels.iter().filter(|&u| !labels.contains(u))
                .collect::<Vec<_>>().len()!=0{continue;}
            else {return Some(type_name.clone());}
        }
        return None;
    }

    pub fn edge_obey_schema(&self,src_labels:&Vec<String>,dst_labels:&Vec<String>,edge_labels:&Vec<String>)->Option<String>{
        let src_type_name=self.find_node_typename(src_labels);
        let dst_type_name=self.find_node_typename(dst_labels);
        let edge_type_name=self.find_edge_typename(edge_labels);
        if src_type_name.is_none()||dst_type_name.is_none()||edge_type_name.is_none(){return None;}
        let schema_edge=self.get_schema().edges.get(&edge_type_name.clone().unwrap()).unwrap().clone();
        if schema_edge.base_edges[0].src_type_name!=src_type_name.unwrap()||
            schema_edge.base_edges[0].dst_type_name!=dst_type_name.unwrap(){return None;}
        return edge_type_name;
    }

    pub fn add_index_data(&mut self,vid:i64,labels:&HashSet<String>,field_name:&String,field_data:&String){
        let label=labels.iter().collect::<Vec<_>>()[0];
        let mut vertex_index_key=VertexIndexKey{label:label.clone(),field_data:field_data.clone(),vid:0,field_name:field_name.clone()};

        let mut cursor=self.idx_db.new_cursor().unwrap();
        if cursor.to_gte_key(&bincode::serialize(&vertex_index_key).unwrap()).is_ok(){
            vertex_index_key=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
            if vertex_index_key.label==*label&&vertex_index_key.field_data==*field_data{
                let mut vertex_index_value:VertexIndexValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
                let mut new_vertex_index_key=vertex_index_key.clone();
                let mut new_vertex_index_value=vertex_index_value.clone();
                new_vertex_index_value.count+=1;
                new_vertex_index_value.vids.push(vid);
                new_vertex_index_value.vids.sort();
                new_vertex_index_key.vid=*(new_vertex_index_value.vids.last().unwrap());
                self.idx_db.del(&bincode::serialize(&vertex_index_key).unwrap()).expect("更新index data删除失败");
                self.idx_db.insert(&bincode::serialize(&new_vertex_index_key).unwrap(), &bincode::serialize(&new_vertex_index_value).unwrap()).expect("更新index data插入失败");
                return;
            }
        }
        let new_vertex_index_key=VertexIndexKey{label:label.clone(),field_data:field_data.clone(),vid:vid,field_name:field_name.clone()};
        let new_vertex_index_value=VertexIndexValue{count:1,vids:vec![vid]};
        self.idx_db.insert(&bincode::serialize(&new_vertex_index_key).unwrap(), &bincode::serialize(&new_vertex_index_value).unwrap()).expect("更新index data插入失败");
    }


    //vertex_db,primary_id_db,index_db
    pub fn add_vertex(&mut self,labels:&Vec<String>,properties:&Vec<Property>)->i64{
        let type_name=self.find_node_typename(labels);
        if type_name.is_none(){panic!("create vertex cannot find typename for label {}",labels[0]);}
        let schema_node=self.get_schema().nodes.get(&type_name.clone().unwrap()).unwrap().clone();
        if(schema_node.base_nodes.len()>1){todo!("one typename several basenodes not implemented yet")}
        let schema_labels=&schema_node.base_nodes[0].labels;
        let schema_properties=&schema_node.base_nodes[0].properties;

        let mut obey_schema=true;
        let mut primary_id=String::default();
        let mut lmdb_node_properties:HashMap<String,(String,Type,bool)>=Default::default();
        //验证properties是否满足schema
        for schema_property in schema_properties{
            let property=properties.iter().filter(|&x|x.field==schema_property.0.to_string()).collect::<Vec<_>>();
            if !schema_property.1.0 && property.is_empty(){obey_schema=false;break;}
            if schema_property.1.0 && property.is_empty(){
                match schema_property.1.1{
                    Type::TypeString => lmdb_node_properties.insert(schema_property.0.to_string(), ("".to_string(),schema_property.1.1.clone(),schema_property.1.0)),
                    _=>lmdb_node_properties.insert(schema_property.0.to_string(), ("0".to_string(),schema_property.1.1.clone(),schema_property.1.0)),
                };
            }
            else{
                let property_=property[0];
                match schema_property.1.1{
                    Type::TypeString => if !property_.value.is_string(){obey_schema=false;panic!("{} need String",schema_property.0);},
                    Type::TypeInt => if !property_.value.is_integer(){obey_schema=false;panic!("{} need Int",schema_property.0);},
                    Type::TypeBool=>if !property_.value.is_bool(){obey_schema=false;panic!("{} need Bool",schema_property.0);}
                    Type::TypeFloat => if !property_.value.is_real(){obey_schema=false;panic!("{} need Float",schema_property.0);},
                    Type::TypeDate => if !property_.value.is_date(){obey_schema=false;panic!("{} need Date",schema_property.0);},
                    Type::TypeDatetime => if !property_.value.is_datetime(){obey_schema=false;panic!("{} need Datetime",schema_property.0);},
                }
                //主键
                if schema_property.1.2{primary_id=property_.value.all_type_to_string();}
            }
            lmdb_node_properties.insert(schema_property.0.to_string(), (property[0].value.all_type_to_string(),schema_property.1.1.clone(),schema_property.1.0));
        }
        if obey_schema{
            let primary_to_vid=PrimaryKey{ type_name: type_name.unwrap(), primary_id:primary_id };
            let vid_mdb=self.primary_to_vid_db.get::<Vec<u8>>(&bincode::serialize(&primary_to_vid).unwrap());
            if vid_mdb.is_ok(){
                panic!("node primary key already exists");
            }
            //获取下一个vid,插入点并更新最大vid
            let new_max_vid=self.max_vid+1;
            self.update_max_vid(new_max_vid);
            let key=bincode::serialize(&NodeKey{vid:new_max_vid}).unwrap();
            let node_value=NodeValue{labels:schema_labels.clone(),properties:lmdb_node_properties.clone()};
            let value=bincode::serialize(&node_value).unwrap();
            self.primary_to_vid_db.insert(&bincode::serialize(&primary_to_vid).unwrap(), &key).expect("插入点失败");
            self.vertex_db.insert(&key, &value).expect("插入点失败");
            //更新index data
            for schema_property in schema_properties{
                self.add_index_data(new_max_vid, &schema_labels, schema_property.0,&lmdb_node_properties.get(schema_property.0).unwrap().0);
            } 
            // self.update_vertex_cursors();
            return new_max_vid;
        }
        else{
            panic!("create vertex does not obey schema")
        }
        // }
        return -1;
    }

    pub fn add_edge(&mut self,src_vid:i64,dst_vid:i64,src_labels:&Vec<String>,dst_labels:&Vec<String>,labels:&Vec<String>,properties:&Vec<Property>)->i64{
        let type_name=self.edge_obey_schema(src_labels, dst_labels, labels);
        if type_name.is_none(){panic!("create edge not obey schema")}
        let schema_edge=self.get_schema().edges.get(&type_name.clone().unwrap()).unwrap().clone();
        if(schema_edge.base_edges.len()>1){todo!("one typename several baseedges not implemented yet")}
        let schema_labels=&schema_edge.base_edges[0].mid_node.labels;
        let schema_properties=&schema_edge.base_edges[0].mid_node.properties;

        let mut obey_schema=true;
        let mut lmdb_edge_properties:HashMap<String,(String,Type,bool)>=Default::default();
        for schema_property in schema_properties{
            let property=properties.iter().filter(|&x|x.field==schema_property.0.to_string()).collect::<Vec<_>>();
            if !schema_property.1.0 && property.is_empty(){obey_schema=false;break;}
            if schema_property.1.0 && property.is_empty(){
                match schema_property.1.1{
                    Type::TypeString => lmdb_edge_properties.insert(schema_property.0.to_string(), ("".to_string(),schema_property.1.1.clone(),schema_property.1.0)),
                    _=>lmdb_edge_properties.insert(schema_property.0.to_string(), ("0".to_string(),schema_property.1.1.clone(),schema_property.1.0)),
                };
            }
            else{
                let property_=property[0];
                match schema_property.1.1{
                    Type::TypeString => if !property_.value.is_string(){obey_schema=false;panic!("{} need String",schema_property.0);},
                    Type::TypeInt => if !property_.value.is_integer(){obey_schema=false;panic!("{} need Int",schema_property.0);},
                    Type::TypeBool=>if !property_.value.is_bool(){obey_schema=false;panic!("{} need Bool",schema_property.0);}
                    Type::TypeFloat => if !property_.value.is_real(){obey_schema=false;panic!("{} need Float",schema_property.0);},
                    Type::TypeDate => if !property_.value.is_date(){obey_schema=false;panic!("{} need Date",schema_property.0);},
                    Type::TypeDatetime => if !property_.value.is_datetime(){obey_schema=false;panic!("{} need Datetime",schema_property.0);},
                }
            }
            lmdb_edge_properties.insert(schema_property.0.to_string(), (property[0].value.all_type_to_string(),schema_property.1.1.clone(),schema_property.1.0));
        }
        if obey_schema{
            //获取下一个eid,插入边并更新最大eid
            let new_max_eid=self.max_eid+1;
            self.update_max_eid(new_max_eid);
            let out_edge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: src_vid }, is_src: true }).unwrap();
            let out_edge_value=bincode::serialize(&VertexEdgeValue{ eid: new_max_eid, dst_key: NodeKey { vid: dst_vid } }).unwrap();
            let in_edge_key=bincode::serialize(&VertexEdgeKey{ src_key: NodeKey { vid: dst_vid }, is_src: false }).unwrap();
            let in_edge_value=bincode::serialize(&VertexEdgeValue{ eid: new_max_eid, dst_key: NodeKey { vid: src_vid } }).unwrap();
            self.vertex_edge_db.insert(&out_edge_key, &out_edge_value).expect("插入边失败");
            self.vertex_edge_db.insert(&in_edge_key, &in_edge_value).expect("插入边失败");
            let key=bincode::serialize(&EdgeKey{ eid: new_max_eid, src_key: NodeKey { vid: src_vid }, dst_key: NodeKey { vid: dst_vid } }).unwrap();
            let edge_value=EdgeValue{labels:schema_labels.clone(),properties:lmdb_edge_properties};
            let value=bincode::serialize(&edge_value).unwrap();
            self.edge_db.insert(&key, &value).expect("插入边失败");
            // self.update_vertex_cursors();
            return new_max_eid;
        }
        else{
            panic!("create edge does not obey schema")
        }
        // }
        return -1;
    }

    pub fn delete_index_data(&mut self,vid:i64,type_name:&String,labels:&HashSet<String>,prop_name:&String,prop_value:&String){
        let label=labels.iter().collect::<Vec<_>>()[0].clone();
        let mut vertex_index_key=VertexIndexKey{label:label.clone(),field_data:prop_value.clone(),vid:0,field_name:prop_name.clone()};
        let mut cursor=self.idx_db.new_cursor().unwrap();
        cursor.to_gte_key(&bincode::serialize(&vertex_index_key).unwrap()).expect("数据库不一致,实际没有该索引但是schema中显示存在");
        vertex_index_key=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        if vertex_index_key.label!=*label||vertex_index_key.field_data!=*prop_value{
            panic!("数据库不一致,实际没有该索引但是schema中显示存在")
        }
        let mut vertex_index_value:VertexIndexValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        self.idx_db.del(&bincode::serialize(&vertex_index_key).unwrap()).expect("更新index data删除失败");
        if vertex_index_value.count>1{
            let mut new_vertex_index_key=vertex_index_key.clone();
            let mut new_vertex_index_value=vertex_index_value.clone();
            new_vertex_index_value.count-=1;
            new_vertex_index_value.vids.retain(|&x| x !=vid);
            new_vertex_index_key.vid=*(new_vertex_index_value.vids.last().unwrap());
            self.idx_db.insert(&bincode::serialize(&new_vertex_index_key).unwrap(), &bincode::serialize(&new_vertex_index_value).unwrap()).expect("更新index data插入失败");
        }
    }

    //删除vertex_db,edge_db,vertex_edge_db,primary_to_vid_db里的值
    pub fn delete_vertex(&mut self,node_key:&NodeKey){
        let value=self.vertex_db.get::<Vec<u8>>(&bincode::serialize(node_key).unwrap());
        if value.is_ok(){
            self.deleted_vertex+=1;
            //找到该点的typename和primary key,删除primary_to_vid_db里的值
            let node_value:NodeValue=bincode::deserialize(&value.unwrap()).unwrap();
            let type_name=self.find_node_typename(&node_value.labels.clone().into_iter().collect::<Vec<String>>()).unwrap();
            let mut primary_key_name=self.find_primary_key_name(node_key.vid);
            let primary_key=node_value.properties.get(&primary_key_name).expect(&format!("primary key name {} does not exist",primary_key_name)).0.clone();
            let primary_vid_key=&bincode::serialize(&PrimaryKey{type_name:type_name.clone(),primary_id:primary_key}).unwrap();
            self.primary_to_vid_db.del(primary_vid_key);

            //删除index_data里的值
            let schema_node=self.get_schema().nodes.get(&type_name.clone()).unwrap().clone();
            if(schema_node.base_nodes.len()>1){todo!("one typename several basenodes not implemented yet")}
            let schema_properties=&schema_node.base_nodes[0].properties;
            for schema_property in schema_properties{
                self.delete_index_data(node_key.vid, &type_name, &node_value.labels, schema_property.0, &node_value.properties.get(schema_property.0).unwrap().0);
            }
            //删除vertex_db里的值
            self.vertex_db.del(&bincode::serialize(node_key).unwrap()).expect("删除点失败");

            //删除edge_db和vertex_edge_db里的值,vertex_edge_db需要删掉出边入边和其对应的入边出边(每条边存储两次)
            let mut has_outedge=false;
            let outedge_key=VertexEdgeKey{src_key:node_key.clone(),is_src:true};
            for outedge in self.vertex_edge_db.item_iter(&bincode::serialize(&outedge_key).unwrap()).unwrap(){
                self.deleted_edge+=1;
                has_outedge=true;
                let outedge_value:VertexEdgeValue=bincode::deserialize(outedge.get_value()).unwrap();
                //删除edge_db中的值
                let edge_key=&bincode::serialize(&EdgeKey{src_key:outedge_key.src_key.clone(),eid:outedge_value.eid,dst_key:outedge_value.dst_key.clone()}).unwrap();
                self.edge_db.del(edge_key).expect("删除点失败");
                //获取相应的inedge_key和inedge_value并删除
                let inedge_key=&bincode::serialize(&VertexEdgeKey{src_key:outedge_value.dst_key.clone(),is_src:false}).unwrap();
                let inedge_value=&bincode::serialize(&VertexEdgeValue{eid:outedge_value.eid,dst_key:outedge_key.src_key.clone()}).unwrap();
                self.vertex_edge_db.del_item(inedge_key, inedge_value).expect("删除点失败");
            }
            if has_outedge{
                self.vertex_edge_db.del(&bincode::serialize(&outedge_key).unwrap()).expect("删除点失败");
            }

            let mut has_inedge=false;
            let inedge_key=VertexEdgeKey{src_key:node_key.clone(),is_src:false};
            for inedge in self.vertex_edge_db.item_iter(&bincode::serialize(&inedge_key).unwrap()).unwrap(){
                self.deleted_edge+=1;
                has_inedge=true;
                let inedge_value:VertexEdgeValue=bincode::deserialize(inedge.get_value()).unwrap();
                //删除edge_db中的值
                let edge_key=&bincode::serialize(&EdgeKey{src_key:inedge_value.dst_key.clone(),eid:inedge_value.eid,dst_key:inedge_key.src_key.clone()}).unwrap();
                self.edge_db.del(edge_key).expect("删除点失败");
                //获取相应的inedge_key和inedge_value并删除
                let outedge_key=&bincode::serialize(&VertexEdgeKey{src_key:inedge_value.dst_key,is_src:true}).unwrap();
                let outedge_value=&bincode::serialize(&VertexEdgeValue{eid:inedge_value.eid,dst_key:inedge_key.src_key.clone()}).unwrap();
                self.vertex_edge_db.del_item(outedge_key, outedge_value).expect("删除点失败");
            }
            if has_inedge{
                self.vertex_edge_db.del(&bincode::serialize(&inedge_key).unwrap()).expect("删除点失败");
            }

        }
    }

    pub fn delete_edge(&mut self,edge_key:&EdgeKey){
        if self.edge_db.get::<Vec<u8>>(&bincode::serialize(edge_key).unwrap()).is_ok(){
            self.deleted_edge+=1;
            self.edge_db.del(&bincode::serialize(edge_key).unwrap()).expect("删除边失败");
            let outedge_key=bincode::serialize(&VertexEdgeKey{src_key:edge_key.src_key.clone(),is_src:true}).unwrap();
            let outedge_value=bincode::serialize(&VertexEdgeValue{eid:edge_key.eid,dst_key:edge_key.dst_key.clone()}).unwrap();
            let inedge_key=bincode::serialize(&VertexEdgeKey{src_key:edge_key.dst_key.clone(),is_src:false}).unwrap();
            let inedge_value=bincode::serialize(&VertexEdgeValue{eid:edge_key.eid,dst_key:edge_key.src_key.clone()}).unwrap();
            self.vertex_edge_db.del_item(&outedge_key,&outedge_value).expect("删除边失败");
            self.vertex_edge_db.del_item(&inedge_key, &inedge_value).expect("删除边失败");
        }
    }

    //更改index_data中的值
    pub fn set_index_data(&mut self,vid:i64,type_name:&String,labels:&HashSet<String>,prop_name:&String,old_prop_value:&String,new_prop_value:&String){
        if old_prop_value==new_prop_value{return;}
        let schema_node=self.get_schema().nodes.get(&type_name.clone()).unwrap().clone();
        if(schema_node.base_nodes.len()>1){todo!("one typename several basenodes not implemented yet")}
        let schema_properties=&schema_node.base_nodes[0].properties;
        //删掉旧值的索引,添加新值的索引
        schema_properties.get(prop_name).expect(&format!("schema的{}没有{}",type_name,prop_name));
        self.delete_index_data(vid, type_name, labels, prop_name, old_prop_value);
        self.add_index_data(vid, labels,prop_name, new_prop_value);
    }

    pub fn set_vertex(&mut self,vid:i64,prop_name:&String,prop_value:&PropertyValue){
        //如果更改id,需要先根据vid找到typename,然后搜寻primary_to_vid_db,如果已经存在该key,则set失败
        //如果不存在,则更改vertex_db和primary_to_vid_db中的值
        let primary_key_name=self.find_primary_key_name(vid);
        if prop_name.to_string()==primary_key_name{
            let node_key_mdb=bincode::serialize(&NodeKey{vid:vid}).unwrap();
            let node_value_mdb:Vec<u8>=self.vertex_db.get::<Vec<u8>>(&node_key_mdb).expect("set cannot find node");
            let mut node_value:NodeValue=bincode::deserialize(&node_value_mdb).unwrap();
            let type_name=self.find_node_typename(&node_value.labels.clone().into_iter().collect::<Vec<String>>()).unwrap();
            let type_=node_value.properties.get(prop_name).expect("cannot find set prop").1.clone();

            if !self.judge_type_match(&type_, prop_value){panic!("wrong prop type")};
            let primary_key=PrimaryKey{type_name:type_name.clone(),primary_id:prop_value.all_type_to_string()};
            if self.primary_to_vid_db.get::<Vec<u8>>(&bincode::serialize(&primary_key).unwrap()).is_ok(){
                panic!("primary key {} already exists,set failed",prop_value.print_to_string())
            }
            else{
                //更改primary_to_vid_db中的值,先删除再添加
                let old_id=node_value.properties.get(&primary_key_name).unwrap().0.clone();
                let old_primary_key=PrimaryKey{type_name:type_name.clone(),primary_id:old_id};
                self.primary_to_vid_db.del(&bincode::serialize(&old_primary_key).unwrap()).expect("set failed");
                self.primary_to_vid_db.insert(&bincode::serialize(&primary_key).unwrap(), &node_key_mdb).expect("set failed");
                //更改vertex_db中的值
                let old_prop_value=node_value.properties.get(prop_name).expect("cannot find set prop").clone();
                let new_prop_value=(prop_value.all_type_to_string(),old_prop_value.1.clone(),old_prop_value.2);
                node_value.properties.insert(prop_name.to_string(), new_prop_value);
            
                self.vertex_db.set(&node_key_mdb, &bincode::serialize(&node_value).unwrap()).expect("set failed");
                //更改index_data中的值
                self.set_index_data(vid,&type_name, &node_value.labels, prop_name, &old_prop_value.0, &prop_value.all_type_to_string());
            }
        }
        else{
            let node_key_mdb=bincode::serialize(&NodeKey{vid:vid}).unwrap();
            let node_value_mdb:Vec<u8>=self.vertex_db.get::<Vec<u8>>(&node_key_mdb).expect("set cannot find node");
            let mut node_value:NodeValue=bincode::deserialize(&node_value_mdb).unwrap();

            let old_prop_value=node_value.properties.get(prop_name).expect("cannot find set prop").clone();
            //判断更新的属性值是否满足schema
            if !self.judge_type_match(&old_prop_value.1, prop_value){panic!("wrong prop type")};

            let mut prop_value_str=String::default();
            if prop_value.is_string(){prop_value_str=prop_value.to_string().clone();}
            else{prop_value_str=prop_value.all_type_to_string();}
            if prop_value_str.is_empty()&&old_prop_value.2==false{
                panic!("not optional,cannot remove that property")
            }
            let new_prop_value=(prop_value_str,old_prop_value.1.clone(),old_prop_value.2);
            node_value.properties.insert(prop_name.to_string(), new_prop_value);
            
            self.vertex_db.set(&node_key_mdb, &bincode::serialize(&node_value).unwrap()).expect("set failed");
            //更改index_data中的值
            let type_name=self.find_node_typename(&node_value.labels.clone().into_iter().collect::<Vec<String>>()).unwrap();
            self.set_index_data(vid,&type_name, &node_value.labels, prop_name, &old_prop_value.0, &prop_value.all_type_to_string());
        }
        self.seted_properties+=1;
    }

    pub fn set_edge(&mut self,start_vid:i64,eid:i64,neighbor_bid:i64,prop_name:&String,prop_value:&PropertyValue){
        let edge_key_mdb=bincode::serialize(&EdgeKey{src_key:NodeKey { vid: start_vid },eid:eid,dst_key:NodeKey { vid: neighbor_bid }}).unwrap();
        let edge_value_mdb:Vec<u8>=self.edge_db.get::<Vec<u8>>(&edge_key_mdb).expect("set cannot find edge");
        let mut edge_value:EdgeValue=bincode::deserialize(&edge_value_mdb).unwrap();

        let old_prop_value=edge_value.properties.get(prop_name).expect("cannot find set prop");
        if !self.judge_type_match(&old_prop_value.1, prop_value){panic!("wrong prop type")};

        let mut prop_value_str=String::default();
        if prop_value.is_string(){prop_value_str=prop_value.to_string().clone();}
        else{prop_value_str=prop_value.all_type_to_string();}
        if prop_value_str.is_empty()&&old_prop_value.2==false{
            panic!("not optional,cannot remove that property")
        }
        let new_prop_value=(prop_value_str,old_prop_value.1.clone(),old_prop_value.2);
        edge_value.properties.insert(prop_name.to_string(), new_prop_value);
            
        self.edge_db.set(&edge_key_mdb, &bincode::serialize(&edge_value).unwrap()).expect("set failed");
        self.seted_properties+=1;
    }
}