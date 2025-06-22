use std::{collections::{HashSet, HashMap}};

use super::{SchemaGraph, RegularQuery, QueryPart, SingleQuery, MatchClause, PatternPart, NodePattern, ExprType, SchemaBaseNode, SchemaBaseEdge};

pub struct Validator<'a>{
    schema_graph:&'a SchemaGraph,
    regular_query:&'a RegularQuery,
    //valid:bool,
}

impl<'a> Validator<'a>{
    pub fn new(schema_graph:&'a SchemaGraph,regular_query:&'a RegularQuery)->Self{
        Validator { schema_graph, regular_query, }
    }
    //对成员regular query进行检验
    pub fn validate(&self)->bool{
        //所有sgl query必须合法
        for sgl_query in &self.regular_query.single_querys {
            let res=self.validate_sgl_query(sgl_query);
            if(!res){
                return false;
            }
        }
        return true;
    }
    //对单个查询进行检验
    pub fn validate_sgl_query(&self,sgl_query:&SingleQuery)->bool{
        //所有query part必须合法
        for query_part in &sgl_query.query_parts {
            let res=self.validate_query_part(query_part);
            if(!res){
                return false;
            }
        }
        return true;
    }
    //对单个query part进行检验
    pub fn validate_query_part(&self,query_part:&QueryPart)->bool{
        //目前只验证match 子句
        if(query_part.match_clause.is_some()){
            let res=self.validate_match(query_part.match_clause.as_ref().unwrap());
            return res;
        }
        return true;
    }
    //检验match子句
    pub fn validate_match(&self,match_clause:&MatchClause)->bool{
        // let curr_node=match_clause.patterns.
        //所有的pattern part都必须合法
        for pattern in &match_clause.patterns {
            let res=self.validate_match_pattern_part(pattern);
            if !res{
                return false;
            }
        }
        return true;
    }
    //检验单个match part
    //目前来说，边只有一个label，与边类型一一对应
    pub fn validate_match_pattern_part(&self,pattern_part:&PatternPart)->bool{
        let mut curr_node=&pattern_part.node_pattern;
        //所有的pattern_element_chain必须合法
        if !pattern_part.pattern_element_chains.is_empty(){
            for pattern_element_chain in &pattern_part.pattern_element_chains {
                let rp=&pattern_element_chain.rp;
                let dst_node=&pattern_element_chain.node_pattern;
                //println!("rd:{:?}",rp.rd);
                if rp.rd.labels.is_empty(){
                    //匿名边类型,只需两个类型之间有边即可
                    //todo
                    return true;
                }else{
                    let mut edge_type=String::from(&rp.rd.labels[0]);
                    edge_type.push_str("Type");
                    let mut edge_schema=self.schema_graph.edges.get(&edge_type);
                    if(edge_schema.is_none()){
                        println!("边类型 :{:?}不存在",edge_type);
                        return false;
                    }
                    let edge_schema=edge_schema.unwrap();
                    //对于所有的base edge，验证是否存在一条合法的边
                    let base_edges=&edge_schema.base_edges;
                    //满足其中一个即可
                    let mut temp_flag=false;
                    for base_edge in base_edges {
                        //根据方向，验证两端点的类型、属性是否一致
                        match rp.direction {
                            super::LinkDirection::RightToLeft => {
                                let res=self.validate_edge_pattern(dst_node, curr_node, base_edge);
                                //若不合法，直接验证下一个base edge
                                if !res{
                                    continue;
                                }
                            },
                            super::LinkDirection::LeftToRight => {
                                let res=self.validate_edge_pattern(curr_node, dst_node, base_edge);
                                //若不合法，直接验证下一个base edge
                                if !res{
                                    continue;
                                }
                            },
                            super::LinkDirection::NotSpecified => {
                                let res1=self.validate_edge_pattern(dst_node, curr_node, base_edge);
                                let res2=self.validate_edge_pattern(curr_node, dst_node, base_edge);
                                //满足其中一个方向即可
                                if !(res1 || res2){
                                    continue;
                                }
                            },
                            super::LinkDirection::Never => {panic!("wrong direction!")},
                        }
                        //验证边的类型，属性是否一致(抽象方法，根据node properties和base node验证合法性)
                        let node_properties=&pattern_element_chain.rp.rd.properties;
                        let base_node=&base_edge.mid_node;
                        let res=self.validate_properties_by_base_node(node_properties, base_node);
                        if(!res){
                            continue;
                        }
                        temp_flag=true;
                        break;
                    }
                    if(!temp_flag){
                        println!("查询边模式不符合边类型{:?}:\n{:?}",edge_type,edge_schema);
                        return false;
                    }
                }
                curr_node=dst_node;
            }
        }else{
            //只验证单个curr_node
            let (src_valid,src_type)=self.validate_node_pattern(curr_node);
            if(!src_valid){
                return false;
            }
        }
        return true;
    }
    //验证cypher中两端点的类型是否满足边schema定义的类型,默认方向为src->dst
    pub fn validate_edge_pattern(&self,src_node:&NodePattern,dst_node:&NodePattern,base_edge:&SchemaBaseEdge)->bool{
        let (src_valid,src_type)=self.validate_node_pattern(src_node);
        if !(src_valid && src_type==base_edge.src_type_name){
            return false;
        }
        let (dst_valid,dst_type)=self.validate_node_pattern(dst_node);
        if !(dst_valid && dst_type==base_edge.dst_type_name){
            return false;
        }
        return true;
    }
    //检验输入的properties是否符合base node
    pub fn validate_properties_by_base_node(&self,properties:&HashMap<String,ExprType>,base_node:&SchemaBaseNode)->bool{
        let schema_properties=&base_node.properties;
        //所有的property必须合法
        for property in properties {
            if !schema_properties.contains_key(property.0){
                return false;
            }
            //todo:值类型验证
        }
        return true;
    }
    //根据schema对node pattern进行类型检验，属性检验，(属性值类型检验暂未做),返回值为 是否合法(bool)，节点的类型(String)
    pub fn validate_node_pattern(&self,node_pattern:&NodePattern)->(bool,String){
        //检验labels
        let node_type=self.get_node_type_by_label(&node_pattern.labels);
        if(node_type.is_empty()){
            println!("labels :{:?} 不匹配任何一个类型",node_pattern.labels);
            return (false,node_type);
        }
        //检验properties
        let schema_node=self.schema_graph.nodes.get(&node_type).unwrap();
        let node_properties=&node_pattern.properties;
        //满足其中一个base node即可
        for base_node in &schema_node.base_nodes {
            let mut flag=self.validate_properties_by_base_node(node_properties,base_node);
            if(flag){
                return (true,node_type);
            }
        }
        println!("查询点模式：\n{:?}\n不符合点类型{:?}:\n{:?}",node_pattern,node_type,schema_node);
        return (false,node_type);
    }
    //根据点的标签集获取其类型
    //以标签个数最大匹配数来确定其类型
    pub fn get_node_type_by_label(&self,labels:&Vec<String>)->String{
        let labels=labels.clone().into_iter().collect::<HashSet<String>>();
        let mut curr_type=&String::default();
        let mut curr_len=0;
        for node in  &self.schema_graph.nodes{
            for base_node in &node.1.base_nodes {
                let base_node_labels=&base_node.labels;
                let len=base_node_labels.len();
                if base_node_labels.is_superset(&labels) && len>curr_len{
                    curr_len=len;
                    curr_type=node.0;
                }
            }
        }
        return curr_type.clone();
    }
}