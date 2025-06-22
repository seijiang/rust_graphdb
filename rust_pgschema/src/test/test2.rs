use std::collections::{HashMap, HashSet};

use lmdb_rs::{EnvBuilder, DbFlags};

use crate::{NodeKey, NodeValue, Type};

pub fn test2(){
    let data_path="test_data".to_string();
    let mut vertex_path=data_path.clone();
    vertex_path.push_str("/vertex_data");
    let mut edge_path=data_path.clone();
    edge_path.push_str("/edge_data");
    let vertex_edge_path=data_path.clone()+"/vertex_edge";
    let env = EnvBuilder::new().open(&vertex_path, 0o777).unwrap();
    let db_handle = env.get_default_db(DbFlags::empty()).unwrap();
    let txn = env.new_transaction().unwrap();
    let mut db = txn.bind(&db_handle);
    let mut cursor=db.new_cursor().unwrap();
    cursor.to_first().expect("initial error");
    let mut i=0;
    loop{
        i+=1;
        if cursor.to_next_item().is_err(){break;}
    }
    println!("vertex num:{}",i);
    let key=bincode::serialize(&NodeKey{ vid: 202020 }).unwrap();
    let mut properties:HashMap<String,(String,Type,bool)>=Default::default();
    properties.insert("id".to_string(), ("202020".to_string(),Type::TypeInt,false));
    properties.insert("name".to_string(), ("woshinidie".to_string(),Type::TypeString,false));
    let mut labels:HashSet<String>=Default::default();
    labels.insert("Genre".to_string());
    let value=bincode::serialize(&NodeValue{ labels: labels, properties: properties }).unwrap();
    db.insert(&key, &value);

    let mut cursor=db.new_cursor().unwrap();
    cursor.to_first().expect("initial error");
    let mut i=0;
    loop{
        i+=1;
        if cursor.to_next_item().is_err(){break;}
    }
    println!("vertex num:{}",i);
}