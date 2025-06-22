
use std::{collections::{HashSet}, fs};
use std::string::String;
use std::fs::File;
use regex::Regex;
use lmdb_rs::{DbFlags, EnvBuilder, Database,core::DbAllowDups,Environment};
use crate::{ast::*, read_json::Files};
use std::io::{self, BufRead};

#[derive(Debug)]
pub struct DataImporter{
   files:Files,
   graph:Graph, //图模式
   delimiter:String,
   data_save_path:String,
   overwrite:bool,
}

static mut vid:i64=0;
static mut eid:i64=0;
static mut import_node:i64=0;
static mut import_edge:i64=0;
impl DataImporter{
	//根据files中的node信息为schema中的node添加primary_key信息
	pub fn add_primary_key(graph:&Graph,files:&Files)->Graph{
		let mut new_graph=graph.clone();
		for node in &files.vertexs{
			let mut type_name=node.type_name.clone();
			if new_graph.nodes.contains_key(&type_name){
				if new_graph.nodes.get(&type_name).unwrap().base_nodes.len()>1{todo!("one typename several basenodes not implemented yet")}
				if new_graph.nodes.get(&type_name).unwrap().base_nodes[0].properties.contains_key(&node.primary){
					new_graph.nodes.get_mut(&type_name).unwrap().base_nodes[0].properties.get_mut(&node.primary).unwrap().2=true;
				}
				else{
					panic!("primary key name {} does not exist in schema",node.primary);
				}
			}
			else{
				panic!("json file does not obey schema");
			}
		}
		return new_graph;
	}
    pub fn new(files:&Files,graph:&Graph,delimiter:String,data_save_path:String,overwrite:bool)->Self{
		let schema_path=data_save_path.clone()+"/schema_data";
		let env = EnvBuilder::new().open(schema_path, 0o777).unwrap();
		let db_handle = env.get_default_db(DbFlags::empty()).unwrap();
		let txn = env.new_transaction().unwrap();
		let db = txn.bind(&db_handle);
		let new_graph=Self::add_primary_key(graph, files);
		let key_for_mdb: Vec<u8> = bincode::serialize(&files.graph_name).unwrap();
		let value_for_mdb:Vec<u8> = bincode::serialize(&new_graph).unwrap();
		db.set(&key_for_mdb, &value_for_mdb).expect("更新插入失败");
		txn.commit();
        DataImporter { files:files.clone(), graph:new_graph.clone(),delimiter,data_save_path,overwrite}
    }
	//添加属性索引
	pub fn add_index_data(index_db:&Database,vid_:i64,labels:&HashSet<String>,field_name:&String,field_data:&String){
        let label=labels.iter().collect::<Vec<_>>()[0];
        let mut vertex_index_key=VertexIndexKey{label:label.clone(),field_data:field_data.clone(),vid:0,field_name:field_name.clone()};

        let mut cursor=index_db.new_cursor().unwrap();
        if cursor.to_gte_key(&bincode::serialize(&vertex_index_key).unwrap()).is_ok(){
            vertex_index_key=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
            if vertex_index_key.label==*label&&vertex_index_key.field_data==*field_data{
                let mut vertex_index_value:VertexIndexValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
                let mut new_vertex_index_key=vertex_index_key.clone();
                let mut new_vertex_index_value=vertex_index_value.clone();
                new_vertex_index_value.count+=1;
                new_vertex_index_value.vids.push(vid_);
                new_vertex_index_value.vids.sort();
                new_vertex_index_key.vid=*(new_vertex_index_value.vids.last().unwrap());
                index_db.del(&bincode::serialize(&vertex_index_key).unwrap()).expect("更新index data删除失败");
                index_db.insert(&bincode::serialize(&new_vertex_index_key).unwrap(), &bincode::serialize(&new_vertex_index_value).unwrap()).expect("更新index data插入失败");
                return;
            }
        }
        let new_vertex_index_key=VertexIndexKey{label:label.clone(),field_data:field_data.clone(),vid:vid_,field_name:field_name.clone()};
        let new_vertex_index_value=VertexIndexValue{count:1,vids:vec![vid_]};
        index_db.insert(&bincode::serialize(&new_vertex_index_key).unwrap(), &bincode::serialize(&new_vertex_index_value).unwrap()).expect("更新index data插入失败");
    }
	//删除属性索引
	pub fn delete_index_data(index_db:&Database,vid_:i64,labels:&HashSet<String>,prop_name:&String,prop_value:&String){
        let label=labels.iter().collect::<Vec<_>>()[0].clone();
        let mut vertex_index_key=VertexIndexKey{label:label.clone(),field_data:prop_value.clone(),vid:0,field_name:prop_name.clone()};
        let mut cursor=index_db.new_cursor().unwrap();
        cursor.to_gte_key(&bincode::serialize(&vertex_index_key).unwrap()).expect("数据库不一致,实际没有该索引但是schema中显示存在");
        vertex_index_key=bincode::deserialize(cursor.get_key().unwrap()).unwrap();
        if vertex_index_key.label!=*label||vertex_index_key.field_data!=*prop_value{
            panic!("数据库不一致,实际没有该索引但是schema中显示存在")
        }
        let mut vertex_index_value:VertexIndexValue=bincode::deserialize(cursor.get_value().unwrap()).unwrap();
        index_db.del(&bincode::serialize(&vertex_index_key).unwrap()).expect("更新index data删除失败");
        if vertex_index_value.count>1{
            let mut new_vertex_index_key=vertex_index_key.clone();
            let mut new_vertex_index_value=vertex_index_value.clone();
            new_vertex_index_value.count-=1;
            new_vertex_index_value.vids.retain(|&x| x !=vid_);
            new_vertex_index_key.vid=*(new_vertex_index_value.vids.last().unwrap());
            index_db.insert(&bincode::serialize(&new_vertex_index_key).unwrap(), &bincode::serialize(&new_vertex_index_value).unwrap()).expect("更新index data插入失败");
        }
    }

	//更改index_data中的值
	pub fn set_index_data(basenode:&BaseNode,index_db:&Database,vid_:i64,labels:&HashSet<String>,prop_name:&String,old_prop_value:&String,new_prop_value:&String){
		if old_prop_value==new_prop_value{return;}
		let schema_properties=basenode.properties.clone();
		//删掉旧值的索引,添加新值的索引	
		if schema_properties.get(prop_name).expect(&format!("schema的没有{}",prop_name)).2{
			Self::delete_index_data(index_db,vid_, labels, prop_name, old_prop_value);
			Self::add_index_data(index_db,vid_, labels,prop_name, new_prop_value);
		}
	}
    //若节点数据符合相应模式，则插入数据
	pub fn node_conform_schema(node_schema:&Vec<BaseNode>,values:&Vec<&str>,columns:&Vec<String>,overwrite:bool,node_type_name:&String,db:&Database,primary_to_vid_db:&Database,index_db:&Database)->bool{
		//println!("{:?}",columns);
		// let label_index=columns.iter().position(|x| x==":LABEL").expect("数据未包含:LABEL域!");
		// let temp=values.get(label_index).expect("数据列与头行不同!");
		// let labels:HashSet<&str>=temp.split(";").collect();

		let mut props=Vec::<&str>::new();
		let mut flag=false;

		let type_int = Regex::new(r"^-?\d+$").unwrap();
		let type_float=Regex::new(r"^-?\d+(\.\d+)?$").unwrap();
		let type_date=Regex::new(r"^\d\d\d\d-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])$").unwrap();
		let type_datetime=Regex::new(r"^\d\d\d\d-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])\s+([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]$").unwrap();
		let type_bool = Regex::new(r"^((f|F)(a|A)(l|L)(s|S)(e|E))|((t|T)(r|R)(u|U)(e|E))$").unwrap();
		//查找所有的BaseNodeType，若符合其中一个，则直接将值插入
		for base_node_type in node_schema {
			//模式标签与数据标签不同，遍历下一个basenodetype
			// let temp2:&HashSet<String>=&base_node_type.labels;
			// let schema_labels:HashSet<&str>=temp2.iter().map(|x| x.as_str()).collect();
			// let diff:HashSet<_>=schema_labels.symmetric_difference(&labels).collect();
			// if(diff.is_empty()==false){
			// 	continue;
			// }

			let mut primary_key:PrimaryKey=Default::default();
			let mut node_data=NodeValue::default();
			primary_key.type_name=node_type_name.clone();
			node_data.labels=base_node_type.labels.clone();

			//比较值类型
			flag=true;
			for i in 0..values.len() {
				let mut prop_name=columns.get(i).unwrap().clone();
				let mut csv_value=*values.get(i).unwrap();
				if(prop_name==":LABEL") {
					continue;
				}
				if(prop_name.ends_with(":ID")){
					let len=prop_name.len();
					prop_name.truncate(len-3);
					primary_key.primary_id=csv_value.to_string();
				}
				let type_=&base_node_type.properties.get(&prop_name).unwrap().1;
				let is_optional=base_node_type.properties.get(&prop_name).unwrap().0;
				//println!("{:?} -- {:?}",prop_name,type_);
				//验证值类型
				if !(is_optional&&csv_value.is_empty()){
					match type_{
						Type::TypeString=>{}
						Type::TypeInt=>
							if(type_int.is_match(csv_value)==false){
								panic!("{} not int",csv_value);
							}
						Type::TypeBool=>{
							if type_bool.is_match(csv_value)==false{
								panic!("{} not bool",csv_value);
							}
							if csv_value.starts_with("f")||csv_value.starts_with("F"){
								csv_value="false";
							}
							else{
								csv_value="true";
							}
						}
						Type::TypeFloat=>
							if(type_float.is_match(csv_value)==false){
								panic!("{} not float",csv_value);
							}
						Type::TypeDate=>
							if(type_date.is_match(csv_value)==false){
								panic!("{} not date",csv_value);
							}
						Type::TypeDatetime=>
							if(type_datetime.is_match(csv_value)==false){
								panic!("{} not datetime",csv_value);
							}
					}
				};
				//添加nodevalue中的属性
				node_data.properties.insert(prop_name, (csv_value.to_string(),type_.clone(),is_optional));
			}
			if (flag) {
				//按该模式插入
				// let mut primary_key=String::default();
				let mut is_new=true;
				let key=unsafe{NodeKey{vid:vid}};
				let mut key_for_mdb: Vec<u8> = bincode::serialize(&key).unwrap();
				let primary_vid_key=bincode::serialize(&primary_key).unwrap();
				let vid_key=primary_to_vid_db.get(&primary_vid_key);
				if vid_key.is_ok(){
					key_for_mdb=vid_key.unwrap();
					is_new=false;
				}
				let value_for_mdb=bincode::serialize(&node_data).unwrap();
				//println!("key {:?}--value {:?}",&key,&node_data);
				if (overwrite) {
					db.set(&key_for_mdb, &value_for_mdb).expect("更新插入失败");
				}else{
					db.insert(&key_for_mdb, &value_for_mdb).expect("插入失败");
				}
				if is_new{
					for property in &node_data.properties{
						let vid_:NodeKey=bincode::deserialize(&key_for_mdb).unwrap();
						Self::add_index_data(index_db, vid_.vid, &node_data.labels, property.0, &property.1.0);
					}
					primary_to_vid_db.insert(&primary_vid_key,&key_for_mdb);
					unsafe{vid+=1;}
				}
				else{
					for property in &node_data.properties{
						let vid_:NodeKey=bincode::deserialize(&key_for_mdb).unwrap();
						let old_value:NodeValue=bincode::deserialize(&db.get::<Vec<u8>>(&key_for_mdb).unwrap()).unwrap();
						Self::set_index_data(base_node_type,index_db, vid_.vid, &node_data.labels, property.0,&old_value.properties.get(property.0).unwrap().0,&property.1.0);
					}
				}
				unsafe{import_node+=1;}
				return true;
			}
		}
		return false;
	}

    //导入点和边
    pub fn import(&mut self)->bool{
		//primary_to_vid_db
		let primary_to_vid_save_path=self.data_save_path.clone()+"/primary_to_vid";//key为PrimaryKey,value为vid,存储边的时候需要
		let primary_to_vid_env = EnvBuilder::new().map_size(1024*1024*1024*30).open(primary_to_vid_save_path.clone(), 0o777).unwrap();
		let primary_to_vid_db_handle = primary_to_vid_env.get_default_db(DbFlags::empty()).unwrap();
		let primary_to_vid_txn = primary_to_vid_env.new_transaction().unwrap();
		let primary_to_vid_db = primary_to_vid_txn.bind(&primary_to_vid_db_handle);

		let primary_key_vid=PrimaryKey{ type_name: "max_vid".to_string(), primary_id:"".to_string()  };
        let max_vid_mdb=primary_to_vid_db.get(&bincode::serialize(&primary_key_vid).unwrap());
		if max_vid_mdb.is_ok(){
			let max_vid:NodeKey=bincode::deserialize(max_vid_mdb.unwrap()).unwrap();
			unsafe{vid=max_vid.vid+1;}
		}
		//index_db(属性索引)
		let index_save_path=self.data_save_path.clone()+"/index_data";
		let index_env = EnvBuilder::new().map_size(1024*1024*1024*30).open(index_save_path, 0o777).unwrap();
		// unsafe { lmdb_sys::mdb_env_set_maxkeysize(index_env, 1024 * 1024) };
		let index_db_handle = index_env.get_default_db(DbFlags::empty()).unwrap();
		let index_txn = index_env.new_transaction().unwrap();
		let index_db = index_txn.bind(&index_db_handle);
		//vertex_db
		let vertex_save_path=self.data_save_path.clone()+"/vertex_data";
		let vertex_env = EnvBuilder::new().map_size(1024*1024*1024*30).open(vertex_save_path, 0o777).unwrap();
		let vertex_db_handle = vertex_env.get_default_db(DbFlags::empty()).unwrap();
		let vertex_txn = vertex_env.new_transaction().unwrap();
		let vertex_db = vertex_txn.bind(&vertex_db_handle);
        for file in &self.files.vertexs{
                println!("导入点{}:{}",file.type_name.to_string(),self.import_node(&file.path,&file.type_name,file.columns.clone(),file.header,file.primary.to_string(),&self.delimiter,&vertex_db,self.overwrite,&self.files.graph_name,&primary_to_vid_db,&index_db));
        }
		//存储目前最大的vid值
		primary_to_vid_db.set(&bincode::serialize(&primary_key_vid).unwrap(), &bincode::serialize(&unsafe{NodeKey{vid:vid-1}}).unwrap()).expect("插入失败");


		let primary_key_eid=PrimaryKey{ type_name: "max_eid".to_string(), primary_id:"".to_string()  };
		let max_eid_mdb=primary_to_vid_db.get(&bincode::serialize(&primary_key_eid).unwrap());
		if max_eid_mdb.is_ok(){
			let max_eid:NodeKey=bincode::deserialize(max_eid_mdb.unwrap()).unwrap();
			unsafe{eid=max_eid.vid+1;}
		}

		//vertex_edge_db
		let vertex_edge_path=self.data_save_path.clone()+"/vertex_edge";//以VertexEdgeKey和VertexEdgeValue作为kv
		let vertex_edge_env = EnvBuilder::new().map_size(1024*1024*1024*30).open(vertex_edge_path, 0o777).unwrap();
		let vertex_edge_db_handle = vertex_edge_env.get_default_db(DbAllowDups).unwrap();
		let vertex_edge_txn = vertex_edge_env.new_transaction().unwrap();
		let vertex_edge_db = vertex_edge_txn.bind(&vertex_edge_db_handle);
		//edge_db
		let edge_save_path=self.data_save_path.clone()+"/edge_data";
		let edge_env = EnvBuilder::new().map_size(1024*1024*1024*30).open(edge_save_path, 0o777).unwrap();
		let edge_db_handle = edge_env.get_default_db(DbFlags::empty()).unwrap();
		let edge_txn = edge_env.new_transaction().unwrap();
		let edge_db = edge_txn.bind(&edge_db_handle);
        for file in &self.files.edges{
            println!("导入边{}:{}",file.type_name.to_string(),self.import_edge(&file.path, &file.src_type_name, &file.dst_type_name, &file.type_name, file.columns.clone(),file.header,&self.delimiter, &edge_db, self.overwrite,&self.files.graph_name,&primary_to_vid_db,&vertex_edge_db));
        }
		println!("\n总共导入{}个点, {}条边",unsafe{import_node},unsafe{import_edge});
		primary_to_vid_db.set(&bincode::serialize(&primary_key_eid).unwrap(), &bincode::serialize(&unsafe{NodeKey{vid:eid-1}}).unwrap()).expect("插入失败");
		//vertex_txn.commit().expect("提交点事务失败");
		vertex_txn.commit().expect("提交点事务失败");
		index_txn.commit().expect("提交属性索引事务失败");
		primary_to_vid_txn.commit().expect("提交事务失败");
		edge_txn.commit().expect("提交边事务失败");
		vertex_edge_txn.commit().expect("提交点边对应事务失败");
		// fs::remove_dir_all(primary_to_vid_save_path).expect("删除临时文件失败");
        return true;
    }
    
    //插入节点数据
	pub fn import_node(&self,csv_path:&String,node_type_name:&String,columns:Vec<String>,header:i32,primary:String,delimiter:&String,vertex_db:&Database,overwrite:bool,graph_name:&String,primary_to_vid_db:&Database,index_db:&Database)->bool
	{	
		//从指定graph_type中获取node_type所有可行的结构
		if(self.graph.nodes.contains_key(node_type_name)==false){
			println!("类型 {} 模式未定义!",&node_type_name);
			return false;
		}

		let node_schema=&self.graph.nodes.get(node_type_name).unwrap().base_nodes;
		let csv_file = File::open(csv_path).expect("open file with errors");
		let mut line_index=0;


		for line in io::BufReader::new(csv_file).lines() {
				let temp=line.unwrap();
				let temp2:Vec<&str>=temp.split(delimiter).collect();
				if(line_index>=header){
					if(Self::node_conform_schema(&node_schema,&temp2,&columns,overwrite,&node_type_name,&vertex_db,primary_to_vid_db,index_db)==false){
						println!("数据值{:?}不符合节点{:?}的模式！",&temp2,&node_type_name);
						return false;
					}
				}
				line_index+=1;
		}
		print!("成功插入{}条记录,",line_index-header);
		return true;
	}

    //若边的数据符合相应的边模式，则插入数据
	pub fn edge_conform_schema(edge_schema:&Vec<BaseEdge>,values:&Vec<&str>,columns:&Vec<String>,overwrite:bool,src_type_name:&String,dst_type_name:&String,edge_type_name:&String,header:i32,db:&Database,primary_to_vid_db:&Database,vertex_edge_db:&Database)->bool{
		// let label_index=columns.iter().position(|x| x==":TYPE").expect("数据未包含:LABEL域!");
		// let temp=values.get(label_index).expect("数据列与头行不同!");
		// let labels:HashSet<&str>=temp.split(";").collect();
		let mut flag=false;

		let type_int = Regex::new(r"^-?\d+$").unwrap();
		let type_float=Regex::new(r"^-?\d+(\.\d+)?$").unwrap();
		let type_datetime=Regex::new(r"^\d\d\d\d-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])\s+([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]$").unwrap();
    	let type_date=Regex::new(r"^\d\d\d\d-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])$").unwrap();
		let type_bool = Regex::new(r"^(f|F)(a|A)(l|L)(s|S)(e|E)|(t|T)(r|R)(u|U)(e|E)$").unwrap();
		//查找所有的BaseEdgeType，验证起点、终点的类型
		for base_edge in edge_schema {
			//println!("src {},schema src {} .dst {},schema dst {}!",src_type_name,&base_edge_type.src_type_name,dst_type_name,&base_edge_type.dst_type_name);
			
			//两端点的类型验证，不符合则遍历下一个BaseEdgeType
			if(src_type_name!=&base_edge.src_type_name || dst_type_name !=&base_edge.dst_type_name){
				continue;
			}

			//中间点类型验证，标签不同则遍历下一个BaseEdgeType
			// let temp2:&HashSet<String>=&base_edge.mid_node.labels;
			// let schema_labels:HashSet<&str>=temp2.iter().map(|x| x.as_str()).collect();
			// let diff:HashSet<_>=schema_labels.symmetric_difference(&labels).collect();
			// if(diff.is_empty()==false){
			// 	continue;
			// }
			
			flag=true;
			let mut src_key:String=Default::default();
			let mut dst_key:String=Default::default();
			let mut edge_data=EdgeValue::default();
			edge_data.labels=base_edge.mid_node.labels.clone();
			for i in 0..values.len() {
				let mut prop_name=columns.get(i).unwrap().clone();
				if(prop_name==":TYPE") {
					continue;
				}
				let csv_value=values.get(i).unwrap();
				if(prop_name==":START_ID") {
					src_key=csv_value.to_string();
					continue;
				}else if(prop_name==":END_ID") {
					dst_key=csv_value.to_string();
					continue;
				}
				//SKIP列处理?
				if(prop_name=="SKIP"){
					continue;
				}
				//值类型验证类型
				let type_=&base_edge.mid_node.properties.get(&prop_name).unwrap().1;
				let is_optional=base_edge.mid_node.properties.get(&prop_name).unwrap().0;
				//println!("{:?} -- {:?}",prop_name,type_);
				if !(is_optional&&csv_value.is_empty()){
					match type_{
						Type::TypeString=>{}
						Type::TypeInt=>
							if(type_int.is_match(csv_value)==false){
								panic!("{} not int",csv_value);
							}
						Type::TypeBool=>
							if(type_bool.is_match(csv_value)==false){
								panic!("{} not bool",csv_value);
							}
						Type::TypeFloat=>
							if(type_float.is_match(csv_value)==false){
								panic!("{} not float",csv_value);
							}
						Type::TypeDate=>
							if(type_date.is_match(csv_value)==false){
								panic!("{} not date",csv_value);
							}
						Type::TypeDatetime=>
							if(type_datetime.is_match(csv_value)==false){
								panic!("{} not datetime",csv_value);
							}
					}
				};
				edge_data.properties.insert(prop_name, (csv_value.to_string(),type_.clone(),is_optional));
			}
			if(flag){
				//按该模式插入
				let mut src_primary_key=PrimaryKey{ type_name: src_type_name.clone(), primary_id: src_key };
				let mut dst_primary_key=PrimaryKey{type_name: dst_type_name.clone(), primary_id: dst_key};
				let src_key:NodeKey=bincode::deserialize(primary_to_vid_db.get(&bincode::serialize(&src_primary_key).unwrap()).unwrap()).unwrap();
				let dst_key:NodeKey=bincode::deserialize(primary_to_vid_db.get(&bincode::serialize(&dst_primary_key).unwrap()).unwrap()).unwrap();
				let key=unsafe{EdgeKey{eid:eid,src_key:src_key.clone(),dst_key:dst_key.clone()}};
				let vertex_outedge_key=VertexEdgeKey{ src_key:src_key.clone(), is_src: true };
				let vertex_outedge_value=VertexEdgeValue{ eid: unsafe{eid}, dst_key:dst_key.clone()  };
				let vertex_inedge_key=VertexEdgeKey{ src_key:dst_key.clone(), is_src: false };
				let vertex_inedge_value=VertexEdgeValue{ eid: unsafe{eid}, dst_key:src_key.clone()  };

				let key_for_mdb: Vec<u8> = bincode::serialize(&key).unwrap();
				let value_for_mdb=bincode::serialize(&edge_data).unwrap();
				let vertex_outedge_key_for_mdb=bincode::serialize(&vertex_outedge_key).unwrap();
				let vertex_outedge_value_for_mdb=bincode::serialize(&vertex_outedge_value).unwrap();
				let vertex_inedge_key_for_mdb=bincode::serialize(&vertex_inedge_key).unwrap();
				let vertex_inedge_value_for_mdb=bincode::serialize(&vertex_inedge_value).unwrap();
				if(overwrite){
					db.set(&key_for_mdb, &value_for_mdb).expect("更新插入失败");
				}else{
					db.insert(&key_for_mdb, &value_for_mdb).expect("插入失败");
				};
				assert!(vertex_edge_db.set(&vertex_outedge_key_for_mdb, &vertex_outedge_value_for_mdb).is_ok());
				assert!(vertex_edge_db.set(&vertex_inedge_key_for_mdb, &vertex_inedge_value_for_mdb).is_ok());
				unsafe{eid+=1;}
				unsafe{import_edge+=1;}
				return true;
			}
		}

		return false;
	}

    //插入边数据
	//todo:需要考虑两端点的id都合法？
	pub fn import_edge(&self,csv_path:&String,src_type_name:&String,dst_type_name:&String,edge_type_name:&String,columns:Vec<String>,header:i32,delimiter:&String,edge_db:&Database,overwrite:bool,graph_name:&String,primary_to_vid_db:&Database,vertex_edge_db:&Database)->bool{
		//从指定graph_type中获取edge_type所有可行的结构
		if(self.graph.edges.contains_key(edge_type_name)==false){
			println!("类型 {} 模式未定义!",&edge_type_name);
			return false;
		}
		let edge_schema=&self.graph.edges.get(edge_type_name).unwrap().base_edges;

		let csv_file = File::open(csv_path).expect("open file with errors");
		let mut line_index=0;

		//遍历csv，验证并插入
		for line in io::BufReader::new(csv_file).lines() {
			let temp=line.unwrap();
			let temp2:Vec<&str>=temp.split(delimiter).collect();
			if(line_index>=header){
				if(Self::edge_conform_schema(&edge_schema,&temp2,&columns,overwrite,&src_type_name,&dst_type_name,&edge_type_name,header,edge_db,&primary_to_vid_db,vertex_edge_db)==false){
					println!("数据值{:?}不符合边{:?}的模式！",&temp2,&edge_type_name);
					return false;
				}
			}
			line_index+=1;
		}
		print!("成功插入{}条记录,",line_index-header);
		return true;
	}

    //打印lmdb中数据
	pub fn display_data(&self) {
		println!("=============vertex===============");
        let vertex_save_path=self.data_save_path.clone()+"/vertex_data";
		let env = EnvBuilder::new().open(vertex_save_path, 0o777).unwrap();
		let db_handle = env.get_default_db(DbFlags::empty()).unwrap();
		let txn = env.get_reader().unwrap();
		let db = txn.bind(&db_handle);

		let iterator=db.iter().unwrap();
		for item in iterator{
			let key=item.get_key::<Vec<u8>>();
			let value=item.get_value::<Vec<u8>>();
			let node_key:NodeKey=bincode::deserialize(&key).unwrap();
			let node_value:NodeValue=bincode::deserialize(&value).unwrap();
			println!("key : {:?} ,value : {:?}",&node_key,&node_value);
		}
		println!("==============edge===============");
        let edge_save_path=self.data_save_path.clone()+"/edge_data";
		let env = EnvBuilder::new().open(edge_save_path, 0o777).unwrap();
		let db_handle = env.get_default_db(DbFlags::empty()).unwrap();
		let txn = env.get_reader().unwrap();
		let db = txn.bind(&db_handle);

		let iterator=db.iter().unwrap();
		for item in iterator{
			let key=item.get_key::<Vec<u8>>();
			let value=item.get_value::<Vec<u8>>();
			let edge_key:EdgeKey=bincode::deserialize(&key).unwrap();
			let edge_value:EdgeValue=bincode::deserialize(&value).unwrap();
			println!("key : {:?} ,value : {:?}",&edge_key,&edge_value);
		}
		println!("==================================");
	}
}