use std::{collections::{HashSet,HashMap}, fmt};

use serde::{Serialize,Deserialize};

//属性名对应的类型
#[derive(Debug,Eq, Hash, PartialEq,Clone,Serialize, Deserialize)]
pub enum Type{
    TypeString,
    TypeInt,
    TypeBool,
    TypeFloat,
    TypeDate,
    TypeDatetime,
}

#[derive(Default,Debug,Clone, Serialize, Deserialize)]
//将PrimaryKey和NodeKey一一对应
pub struct PrimaryKey{
    pub type_name:String,
    pub primary_id:String,
}

//NodeKey唯一标识实际数据中的一个点
#[derive(Default,Debug,Clone, Serialize, Deserialize,PartialEq, Eq)]
pub struct NodeKey{
	pub vid:i64,
}

//EdgeKey唯一标识实际数据中的一条边
#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct EdgeKey{
    pub eid:i64,
    pub src_key:NodeKey,
    pub dst_key:NodeKey
}

impl EdgeKey{
    pub fn to_string(&self)->String{
        let mut res=String::default();
        res.push_str(&format!("eid:{},",self.eid));
        res.push_str(&format!("src_vid:{},",self.src_key.vid));
        res.push_str(&format!("dst_vid:{},",self.dst_key.vid));
        return res;
    }
}

//NodeValue存储实际的数据中的一个点的信息
#[derive(Default,Debug,Serialize, Deserialize,Clone)]
pub struct NodeValue{
	pub labels:HashSet<String>,
    //第一个String为prop_name,第二个String为数据中的值,Type为属性类型,bool为是否可选
	pub properties:HashMap<String,(String,Type,bool)>,
}

impl fmt::Display for NodeValue {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Write strictly the first element into the supplied output
        // stream: `f`. Returns `fmt::Result` which indicates whether the
        // operation succeeded or failed. Note that `write!` uses syntax which
        // is very similar to `println!`.
        write!(f,"labels:\n\t");
        for label in &self.labels{
            write!(f,"{}  ",label);
        }
        write!(f,"\nproperties:\n");
        for prop in &self.properties{
            let mut type_="";
            match prop.1.1{
                Type::TypeInt=>{type_="int";}
                Type::TypeFloat=>{type_="float";}
                Type::TypeBool=>{type_="bool";}
                Type::TypeDate=>{type_="date";}
                Type::TypeDatetime=>{type_="datetime";}
                Type::TypeString=>{type_="string";}
            }
            writeln!(f,"\tprop_name:{},  prop_value:{},  prop_type:{},  is_optional:{}",prop.0,prop.1.0,type_,prop.1.2);
        }
        Ok(())
        
    }
}

//EdgeValue存储实际的数据中的一条边的信息
#[derive(Default,Debug,Serialize, Deserialize)]
pub struct EdgeValue{
	pub labels:HashSet<String>,
    //第一个String为prop_name,第二个String为数据中的值,Type为属性类型,bool为是否可选
	pub properties:HashMap<String,(String,Type,bool)>,
}

//以NodeKey和是否是源点作为Key
//用来索引某点的出边和入边
#[derive(Default,Debug,Serialize, Deserialize,Clone)]
pub struct VertexEdgeKey{
    pub src_key:NodeKey,
    pub is_src:bool
}

#[derive(Default,Debug,Serialize, Deserialize,Clone)]
pub struct VertexEdgeValue{
    pub eid:i64,
    pub dst_key:NodeKey,
}

//属性索引数据key,value
#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct VertexIndexKey{
    pub label:String,
    pub field_name:String,
    pub field_data:String,
    pub vid:i64,
}

impl VertexIndexKey{
    pub fn is_empty(&self)->bool{
        return self.field_data=="";
    }
}


#[derive(Default,Debug,Clone, Serialize, Deserialize)]
pub struct VertexIndexValue{
    pub count:usize,
    pub vids:Vec<i64>,
}


impl VertexIndexValue{
    pub fn get_vid_by_index(&self,index:usize)->i64{
        self.vids.get(index).unwrap().clone()
    }
}