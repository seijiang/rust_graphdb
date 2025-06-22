mod ast;
mod grammar;
mod read_json;
mod test;
mod ops;
pub mod my_visitor;
mod data_importer;
use data_importer::DataImporter;
use grammar::*;
use antlr_rust::{InputStream, common_token_stream::CommonTokenStream};
pub use ast::*;
use crate::{my_visitor::MyVisitor, test::test2,test::test1,read_json::Files};
use antlr_rust::tree::Visitable;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};
extern crate clap;
use clap::{App,load_yaml};

fn main() {
    // let start_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    // test1();
    // let end_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    // println!("time:{}",(end_time-start_time).as_secs_f64());
    // return;
    let start_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let yaml = load_yaml!("args.yml");
    let matches = App::from_yaml(yaml).get_matches();

    let data_path=matches.value_of("config").unwrap_or("demo/MovieDemo/file.json");
    let mut files:Files;
    if data_path.ends_with(".json"){
        files=read_json::read_json(data_path);
    }
    else{
        files= serde_json::from_str(&data_path).unwrap();
    }
    let schema_path=files.schema.clone();
    let mut schema="".to_string();
    if schema_path.ends_with(".txt"){
        let mut file = std::fs::File::open(schema_path.clone()).unwrap();
        file.read_to_string(&mut schema).unwrap();
    }
    else{
        schema=schema_path.to_string();
    }
    let delimiter=files.delimiter.clone();
    let mut data_save_path=matches.value_of("save_path").unwrap_or("lmdb_data/").to_string();
    let graph_name=&files.graph_name;
    if !data_save_path.ends_with("/"){data_save_path.push_str("/");}
    data_save_path.push_str(graph_name);

    let overwrite=matches.value_of("overwrite").unwrap_or("false")=="true";
    let lexer = pgsLexer::new(InputStream::new(&schema[..]));
    let source = CommonTokenStream::new(lexer);
    let mut parser = pgsParser::new(source);
    let parse_tree = parser.pgs().unwrap();
    let mut my_visitor:MyVisitor= Default::default();
    parse_tree.accept(&mut my_visitor);

    let mut importer=DataImporter::new(&files,&my_visitor.graph,delimiter.to_string(),data_save_path.to_string(),overwrite);
    importer.import();
    let end_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("execution time:{}s",(end_time-start_time).as_secs_f64());
    // test1();
    //importer.display_data();
}
