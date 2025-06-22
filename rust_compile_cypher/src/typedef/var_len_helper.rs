use std::{collections::HashMap, string};
use std::ops::{Add, Mul};
use super::{MatchClause, SchemaGraph, LinkDirection};

pub struct VarLenHelper<'a>{
    pub effective_hops:Vec<usize>,
    pub min_hop:usize,
    pub max_hop:usize,
    pub schema:&'a SchemaGraph,
    // pub src_vec:Vec<usize>,
    // pub dst_vec:Vec<usize>,
    pub src_type_idx:Option<usize>,
    pub dst_type_idx:Option<usize>,
    pub access_matrix:Vec<Vec<usize>>,
    pub curr_hop_matirx:Vec<Vec<usize>>,
    pub node_to_idx:HashMap<String,usize>,
    pub len:usize,
    pub direction:&'a LinkDirection,
}

impl<'a> VarLenHelper<'a>{
    pub fn new(min_hop:usize,max_hop:usize,schema:&'a SchemaGraph,src_type:&Option<String>,dst_type:&Option<String>,direction:&'a LinkDirection)->Self{
        //let len=match_clause.patterns.len();
        let len=schema.nodes.len();
        //初始化点到序号
        let mut node_to_idx:HashMap<String,usize>=Default::default();
        let mut idx=0;
        for node in &schema.nodes {
            node_to_idx.insert( node.0.clone(),idx);
            idx+=1;
        }
        // println!("schema:{:?}",schema);
        // println!("源点类型：{:?},终点类型:{:?}",src_type,dst_type);
       // println!("对应关系:{:?}",node_to_idx);
        //初始化可达性矩阵
        let mut access_matrix:Vec<Vec<usize>>=vec![vec![0;len];len];
        for edge in &schema.edges {
            for base_edge in &edge.1.base_edges {
                let schema_src_type= &base_edge.src_type_name;
                let schema_dst_type= &base_edge.dst_type_name;

                // println!("初始源点：{}、初始终点：{}",schema_src_type,schema_dst_type);

                let src_idx=node_to_idx.get(schema_src_type).unwrap();
                let dst_idx=node_to_idx.get(schema_dst_type).unwrap();
                access_matrix[*src_idx][*dst_idx]=1;
            }
        }
        //println!("初始化矩阵:{:?}",access_matrix);
        let mut src_type_idx;
        if src_type.is_none(){
            src_type_idx=None;
        }else{
            src_type_idx=Some(*node_to_idx.get(src_type.as_ref().unwrap()).unwrap());
        }
        let mut dst_type_idx;
        if dst_type.is_none(){
            dst_type_idx=None;
        }else{
            dst_type_idx=Some(*node_to_idx.get(dst_type.as_ref().unwrap()).unwrap());
        }
        //println!("源点：{}、终点：{}",src_type_idx,dst_type_idx);
        let mut curr_hop_matirx=access_matrix.clone();
        VarLenHelper{
            effective_hops:Default::default(),
            min_hop,
            max_hop,
            schema,
            node_to_idx,
            access_matrix,
            len,
            curr_hop_matirx,
            src_type_idx,
            dst_type_idx,
            direction,
        }
    }

    pub fn get_effective_hops(&mut self){
        //初始化到最小跳数
        for hop in 1..self.min_hop {
            self.matrix_mul();
        };

        for hop in self.min_hop..self.max_hop+1 {
            match self.direction {
                LinkDirection::RightToLeft => {
                    if self.valid_hop(self.dst_type_idx, self.dst_type_idx){
                        self.effective_hops.push(hop);
                    }
                },
                LinkDirection::LeftToRight =>{
                    if self.valid_hop(self.src_type_idx, self.dst_type_idx){
                        self.effective_hops.push(hop);
                    }
                },
                LinkDirection::NotSpecified => {
                    if(self.valid_hop(self.src_type_idx, self.dst_type_idx) || self.valid_hop(self.dst_type_idx, self.dst_type_idx)){
                        self.effective_hops.push(hop);
                    }
                },
                LinkDirection::Never => {panic!("expect direction.")},
            }
            //println!("初始化矩阵:{:?}",self.access_matrix);
            //println!("当前跳数:{},可达性矩阵:{:?}",hop,self.curr_hop_matirx);
            self.matrix_mul();
        }
    }

    //根据可达性矩阵判断src->dst方向是否合法
    pub fn valid_hop(&self,src_type_idx:Option<usize>,dst_type_idx:Option<usize>)->bool{
        if(src_type_idx.is_none() && dst_type_idx.is_none()){
            return true;
        }else if self.src_type_idx.is_none(){
            for i in 0..self.len {
                if self.curr_hop_matirx[i][dst_type_idx.unwrap()]!=0{
                    return true;
                }
            }
        }else if self.dst_type_idx.is_none(){
            for dst in &self.curr_hop_matirx[src_type_idx.unwrap()] {
                if *dst!=0{
                    return true;
                }
            }
        }else{
            if(self.curr_hop_matirx[self.src_type_idx.unwrap()][self.dst_type_idx.unwrap()]!=0){
                return true;
            }
        }
        return false;
    }

    pub fn matrix_mul(&mut self){
        //println!("左矩阵：{:?}\n右矩阵:{:?}",self.curr_hop_matirx,self.access_matrix);
        let mut temp=self.curr_hop_matirx.clone();
        for i in 0..self.len{
            for j in 0..self.len{
                let mut res:usize=0;
                for k in 0..self.len{
                    res=res+((self.curr_hop_matirx[i][k])*(self.access_matrix[k][j]));
                }
                temp[i][j]=res;
            }
        }
        self.curr_hop_matirx=temp;
    }
}
