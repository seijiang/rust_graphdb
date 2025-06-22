mod grammar;
mod typedef;
mod ops;
mod optimization;
pub mod execution_plan;
// pub mod symbol_table;
pub mod my_visitor;
// pub mod pattern_graph;
// pub mod filter;
use std::{fs, collections::HashMap};
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::NaiveDateTime;
use execution_plan::ExecutionPlan;
use grammar::*;
use antlr_rust::{InputStream, common_token_stream::CommonTokenStream};
use lmdb_rs::core::{CursorIterator, CursorItemIter, DbAllowDups};
use lmdb_rs::{Environment, Transaction, DbHandle, Cursor, MdbError};
use lmdb_rs::{EnvBuilder,DbFlags,Database};
use typedef::{RuntimeContext, ResultSetInfo, runtime_context};

use crate::my_visitor::MyVisitor;
use crate::typedef::{NodeKey, SchemaGraph, Validator};
use antlr_rust::tree::Visitable;
use std::io::Read;
use std::io::Write;
use std::fs::OpenOptions;
use std::fs::File;
use clap::{App,load_yaml};



fn main() {
    // let start_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();

    let yaml=load_yaml!("args.yml");
    let matches = App::from_yaml(yaml).get_matches();
    //let mut data_path=matches.value_of("data_path").unwrap_or("../rust_pgschema/data").to_owned();
    let mut data_path=matches.value_of("data_path").unwrap_or("../rust_pgschema/lmdb_data/").to_string();
    let graph_name=matches.value_of("graph").unwrap_or("MovieDemo");
    if !data_path.ends_with('/'){data_path.push_str("/");}
    data_path.push_str(graph_name);
    let cypher=matches.value_of("cypher").unwrap_or("test/query_for_movie/e5.txt");
    let mut input = "".to_string();
    if cypher.ends_with(".txt"){
        let mut file = std::fs::File::open(cypher.clone()).unwrap();
        file.read_to_string(&mut input).unwrap();
    }
    else{
        input=cypher.to_string();
    }
    let start_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    //遍历parse tree得到regular query
    // let test_start_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let lexer = CypherLexer::new(InputStream::new(&input[..]));
    let source = CommonTokenStream::new(lexer);
    let mut parser = CypherParser::new(source);
    let parse_tree = parser.oC_Cypher().unwrap();
    let parser_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let mut my_visitor:MyVisitor= Default::default();
    my_visitor.lmdb_data_path=data_path.clone();
    // let test_end_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    parse_tree.accept(&mut my_visitor);
    // let test_end_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();

    let visitor_time= SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    //cypher合法性验证
    let mut schema_env=EnvBuilder::new().open(String::from(data_path.clone()+"/schema_data"), 0o777).unwrap();
    let schema_db_handle:DbHandle = schema_env.get_default_db(DbFlags::empty()).unwrap();
    let mut schema_txn:Transaction = schema_env.new_transaction().unwrap();
    let mut schema_db:Database=schema_txn.bind(&schema_db_handle);
    //println!("schema :{:?}",graph);
    // let valiadator=Validator::new(&graph,&my_visitor.regular_query);
    // println!("validate result:{:?}",valiadator.validate());

    //执行计划生成
    let mut execution_plan=ExecutionPlan::default();
    execution_plan.build(&my_visitor.regular_query);
    let execution_plan_build_time= SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    //获取各种数据库的数据地址
    let vertex_data_path=data_path.clone()+"/vertex_data";
    let edge_data_path=data_path.clone()+"/edge_data";
    let schema_data_path=data_path.clone()+"/schema_data";
    let primary_to_vid_path=data_path.clone()+"/primary_to_vid";
    let vertex_edge_path=data_path.clone()+"/vertex_edge";

    //初始化pattern graph中每个点在runtime_context里的游标index
    let mut vertex_cursor_index=0;
    let mut edge_cursor_index=0;
    for single_query in &my_visitor.regular_query.single_querys{
        for part in &single_query.query_parts{
            for node in &part.pattern_graph.nodes{
                node.borrow_mut().cursor_index=vertex_cursor_index;
                node.borrow_mut().iterator.set_cursor_index(vertex_cursor_index as i32);
                node.borrow_mut().iterator.set_valid(true);
                vertex_cursor_index+=1;
            }
            for relp in &part.pattern_graph.relationships{
                if !relp.borrow().effective_hops.is_empty(){
                    relp.borrow_mut().cursor_start=edge_cursor_index as usize;
                    let max_hop=relp.borrow().effective_hops.last().unwrap().clone();
                    // relp.borrow_mut().iterator.valid=true;
                    edge_cursor_index+=max_hop as i64
                }else{
                    relp.borrow_mut().cursor_index=edge_cursor_index;
                    relp.borrow_mut().iterator.cursor_index=edge_cursor_index;
                    relp.borrow_mut().iterator.valid=true;
                    edge_cursor_index+=1;
                }
            }
        }
    }
    //根据点和边的数量创建vec_cursor,只读数据库,查
    let mut vertex_env_for_cursor=EnvBuilder::new().open(vertex_data_path.clone(), 0o777).unwrap();
    let mut db_handle_for_cursor= vertex_env_for_cursor.get_default_db(DbFlags::empty()).unwrap().clone();
    let mut vertex_txn_for_cursor= vertex_env_for_cursor.get_reader().unwrap();
    let mut vertex_db_for_cursor=vertex_txn_for_cursor.bind(&db_handle_for_cursor);

    let mut edge_env_for_cursor=EnvBuilder::new().open(edge_data_path.clone(), 0o777).unwrap();
    let db_handle_for_cursor:DbHandle = edge_env_for_cursor.get_default_db(DbFlags::empty()).unwrap();
    let mut edge_txn_for_cursor = edge_env_for_cursor.get_reader().unwrap();
    let mut edge_db_for_cursor:Database=edge_txn_for_cursor.bind(&db_handle_for_cursor);

    let mut idx_env_for_cursor=EnvBuilder::new().open(String::from(data_path.clone()+"/index_data"), 0o777).unwrap();
    let db_handle_for_cursor:DbHandle = idx_env_for_cursor.get_default_db(DbFlags::empty()).unwrap();
    let mut idx_txn_for_cursor = idx_env_for_cursor.get_reader().unwrap();
    let mut idx_db_for_cursor:Database=idx_txn_for_cursor.bind(&db_handle_for_cursor);


    let mut vertex_cursors:Vec<Result<Cursor,MdbError>>=Default::default();
    let mut edge_cursors:Vec<Result<Cursor,MdbError>>=Default::default();
    let mut idx_cursors:Vec<Result<Cursor,MdbError>>=Default::default();
    //额外加一个点迭代器，调用过程时用到
    for i in 0..vertex_cursor_index+1{
        let mut cursor=vertex_db_for_cursor.new_cursor();
        cursor.as_mut().unwrap().to_first();
        vertex_cursors.push(cursor);
        let mut cursor=idx_db_for_cursor.new_cursor();
        cursor.as_mut().unwrap().to_first();
        idx_cursors.push(cursor);
    }
    for i in 0..edge_cursor_index{
        let mut cursor=edge_db_for_cursor.new_cursor();
        cursor.as_mut().unwrap().to_first();
        edge_cursors.push(cursor);
    }

    //写数据库,增删改
    let mut vertex_env=EnvBuilder::new().open(vertex_data_path.clone(), 0o777).unwrap();
    let mut db_handle= vertex_env.get_default_db(DbFlags::empty()).unwrap().clone();
    let mut vertex_txn= vertex_env.new_transaction().unwrap();
    let mut vertex_db=vertex_txn.bind(&db_handle);

    let mut edge_env=EnvBuilder::new().open(edge_data_path.clone(), 0o777).unwrap();
    let db_handle:DbHandle = edge_env.get_default_db(DbFlags::empty()).unwrap();
    let mut edge_txn:Transaction = edge_env.new_transaction().unwrap();
    let mut edge_db:Database=edge_txn.bind(&db_handle);

    let mut idx_env=EnvBuilder::new().open(String::from(data_path.clone()+"/index_data"), 0o777).unwrap();
    let db_handle:DbHandle = idx_env.get_default_db(DbFlags::empty()).unwrap();
    let mut idx_txn:Transaction = idx_env.new_transaction().unwrap();
    let mut idx_db:Database=idx_txn.bind(&db_handle);

    let schema_env=EnvBuilder::new().open(schema_data_path.clone(), 0o777).unwrap();
    let primary_to_vid_env=EnvBuilder::new().open(primary_to_vid_path.clone(), 0o777).unwrap();
    let primary_to_vid_db_handle:DbHandle = primary_to_vid_env.get_default_db(DbFlags::empty()).unwrap();
    let primary_to_vid_txn:Transaction = primary_to_vid_env.new_transaction().unwrap();
    let primary_to_vid_db:Database=primary_to_vid_txn.bind(&primary_to_vid_db_handle);

    let vertex_edge_env=EnvBuilder::new().open(vertex_edge_path.clone(), 0o777).unwrap();
    let vertex_edge_db_handle:DbHandle = vertex_edge_env.get_default_db(DbAllowDups).unwrap();
    let vertex_edge_txn:Transaction = vertex_edge_env.new_transaction().unwrap();
    let vertex_edge_db:Database=vertex_edge_txn.bind(&vertex_edge_db_handle);

    let mut runtime_context=RuntimeContext{  result_info: execution_plan.result_info.clone(), schema_db:&schema_db, vertex_cursors: vertex_cursors, edge_cursors:edge_cursors, vertex_db: &vertex_db, edge_db:&edge_db, primary_to_vid_db:&primary_to_vid_db, max_vid: -1, created_vertex: 0, created_edge: 0,  vertex_edge_db: &vertex_edge_db, idx_cursors:idx_cursors, max_eid: -1, updateop_has_grandpa: Default::default(), deleted_vertex: 0, deleted_edge: 0, path_unique: false, seted_properties: 0, idx_db: &idx_db, visited_edges_map: Default::default(), is_union_all: my_visitor.regular_query.is_union_all, execution_complete_time: Default::default() };
    runtime_context.initialize();
    //执行计划执行
    execution_plan.execute(&mut runtime_context);
    let end_time = runtime_context.execution_complete_time;
    drop(runtime_context);
    vertex_txn.commit().expect("提交点事务失败");
    edge_txn.commit().expect("提交边事务失败");
    primary_to_vid_txn.commit().expect("提交事务失败");
    vertex_edge_txn.commit().expect("提交事务失败");
    idx_txn.commit().expect("提交事务失败");
    println!("parser time:{}",(parser_time-start_time).as_secs_f64());
    println!("visitor time:{}",(visitor_time-parser_time).as_secs_f64());
    println!("exeplan_build time:{}",(execution_plan_build_time-visitor_time).as_secs_f64());
    println!("execute time:{}",(end_time-execution_plan_build_time).as_secs_f64());
    println!("total time:{}",(end_time-start_time).as_secs_f64());
}
