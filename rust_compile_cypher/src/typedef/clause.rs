use num_enum::{TryFromPrimitive,IntoPrimitive};

use crate::typedef::pattern_graph::*;
use crate::typedef::symbol_table::SymbolTable;
use crate::typedef::expression::ExprType;
use std::fmt::Debug;
use std::collections::HashMap;

use super::{SymbolNodeScope, SymbolNodeType};

// #[derive(Default,Debug,Clone,PartialEq,Eq)]
// pub struct PartPatternGraph{
//     pub match_pattern_graph:PatternGraph,
//     pub create_pattern_graph:PatternGraph,
//     pub merge_pattern_graph:PatternGraph,
//     pub argument_pattern_graph:PatternGraph,
// }

// impl PartPatternGraph{
//     pub fn get_node(&self,name:String)->Option<Node>{
//         if self.match_pattern_graph.node_map.contains_key(&name){
//             return Some(self.match_pattern_graph.nodes[*self.match_pattern_graph.node_map.get(&name).unwrap()].clone());
//         }
//         if self.create_pattern_graph.node_map.contains_key(&name){
//             return Some(self.create_pattern_graph.nodes[*self.create_pattern_graph.node_map.get(&name).unwrap()].clone());
//         }
//         if self.merge_pattern_graph.node_map.contains_key(&name){
//             return Some(self.merge_pattern_graph.nodes[*self.merge_pattern_graph.node_map.get(&name).unwrap()].clone());
//         }
//         if self.argument_pattern_graph.node_map.contains_key(&name){
//             return Some(self.argument_pattern_graph.nodes[*self.argument_pattern_graph.node_map.get(&name).unwrap()].clone());
//         }
//         return None;
//     }
// }
#[derive(Default,Debug,Clone,PartialEq)]
pub struct QueryPart{
    pub clauses:Vec<Clause>,
    pub pattern_graph:PatternGraph,
    // pub pattern_graphs:PartPatternGraph,//match,create,merge,argument四种pattern graph
    pub symbol_table:SymbolTable,
    pub match_clause:Option<MatchClause>,
    pub return_clause:Option<ReturnClause>,
    pub with_clause:Option<WithClause>,
    pub unwind_clause:Option<UnwindClause>,
    pub create_clauses:Vec<CreateClause>,
    pub set_clauses:Vec<SetClause>,
    pub delete_clauses:Vec<DeleteClause>,
    pub remove_clauses:Vec<RemoveClause>,
    pub merge_clauses:Vec<MergeClause>,
    pub inquery_call_clause:Option<InqueryCallClause>,
    pub standalone_call_clause:Option<StandaloneCallClause>,
}

impl QueryPart{
    //创建pattern graph
    pub fn build_pattern_graph(&mut self){
        let mut pattern_graph=PatternGraph::default();
        pattern_graph.symbol_table=self.symbol_table.clone();
        //match
        if self.match_clause.is_some(){
            for pattern_part in &self.match_clause.clone().unwrap().patterns{
                let mut prev_id:i64;
                let mut curr_id:i64;
                let node_pattern=pattern_part.node_pattern.clone();
                let pattern_element_chains=pattern_part.pattern_element_chains.clone();
                prev_id=pattern_graph.build_or_update_node(node_pattern,Derivation::MATCHED);
                for element_chain in pattern_element_chains{
                    curr_id=pattern_graph.build_or_update_node(element_chain.node_pattern,Derivation::MATCHED);
                    pattern_graph.build_or_update_relationship(element_chain.rp, prev_id, curr_id,Derivation::MATCHED);
                    prev_id=curr_id;
                }
            }
        }
        //argument
        let mut with_id=0;
        for symbol in &pattern_graph.symbol_table.symbols.clone(){
            if symbol.1.scope==SymbolNodeScope::Argument{
                if symbol.1._type==SymbolNodeType::Node && !pattern_graph.node_map.contains_key(symbol.0){
                    pattern_graph.add_node(symbol.0.clone(), Vec::<String>::default(), Vec::<Property>::default(),Derivation::ARGUMENT);
                }
                else if symbol.1._type==SymbolNodeType::Relationship && !pattern_graph.relp_map.contains_key(symbol.0){
                    let mut src_name="@WITH_NODE_".to_string();
                    src_name.push_str(&with_id.to_string());
                    with_id+=1;
                    let mut dst_name="@WITH_NODE_".to_string();
                    dst_name.push_str(&with_id.to_string());
                    with_id+=1;
                    let src_id=pattern_graph.add_node(src_name, Vec::<String>::default(), Vec::<Property>::default(),Derivation::ARGUMENT);
                    let dst_id=pattern_graph.add_node(dst_name, Vec::<String>::default(), Vec::<Property>::default(),Derivation::ARGUMENT);
                    pattern_graph.add_relationship(symbol.0.clone(), Vec::<String>::default(), Vec::<Property>::default(), src_id, dst_id, LinkDirection::Never, -1, -1,Derivation::ARGUMENT,Default::default());
                    pattern_graph.nodes[src_id as usize].borrow_mut().visited=true;
                    pattern_graph.nodes[dst_id as usize].borrow_mut().visited=true;
                }
            }
        }
        //merge和create,遍历所有子句,按照子句加入的顺序创建
        for clause in &self.clauses{
            if let Clause::CreateClause(c)=clause{
                let p=&c.pattern;
                let mut prev_id:i64;
                let mut curr_id:i64;
                for pattern_part in p{
                    let node_pattern=&pattern_part.node_pattern;
                    let pattern_ec=&pattern_part.pattern_element_chains;
                    if pattern_graph.node_map.contains_key(&node_pattern.variable)
                        && pattern_ec.is_empty(){
                            panic!("{} already defined", node_pattern.variable);
                        }
                    prev_id=pattern_graph.build_or_update_node(node_pattern.clone(),Derivation::CREATED);
                    for element_chain in pattern_ec{
                        curr_id=pattern_graph.build_or_update_node(element_chain.node_pattern.clone(),Derivation::CREATED);
                        pattern_graph.build_or_update_relationship(element_chain.rp.clone(), prev_id, curr_id,Derivation::CREATED);
                        prev_id=curr_id;
                    }
                }
            }
            else if let Clause::MergeClause(m)=clause{
                let p=&m.pattern_part;
				let node_pattern=&p.node_pattern;
				let pattern_ec=&p.pattern_element_chains;
				if pattern_graph.node_map.contains_key(&node_pattern.variable)
					&& pattern_ec.is_empty(){
						panic!("{} already defined", node_pattern.variable);
					}
				let mut prev_id:i64;
				let mut curr_id:i64;
				prev_id=pattern_graph.build_or_update_node(node_pattern.clone(),Derivation::MERGED);
				for element_chain in pattern_ec{
					curr_id=pattern_graph.build_or_update_node(element_chain.node_pattern.clone(),Derivation::MERGED);
					pattern_graph.build_or_update_relationship(element_chain.rp.clone(), prev_id, curr_id,Derivation::MERGED);
					prev_id=curr_id;
				}
            }
        }
        self.pattern_graph=pattern_graph;
    }
    pub fn add_clause(&mut self,clause:Clause){
        self.clauses.push(clause.clone());
        match clause{
            Clause::MatchClause(m) => {
                if self.match_clause.is_some(){
                    todo!("one part several matchs is not implemented yet")
                }
                else{
                    self.match_clause=Some(m);
                }
            },
            Clause::ReturnClause(r) => {
                if self.return_clause.is_some(){
                    todo!("one part several returns is not implemented yet")
                }
                else{
                    self.return_clause=Some(r);
                }
            },
            Clause::WithClause(w) => {
                if self.with_clause.is_some(){
                    todo!("one part several withs is not implemented yet")
                }
                else{
                    self.with_clause=Some(w);
                }
            },
            Clause::UnwindClause(u) => {
                if self.unwind_clause.is_some(){
                    todo!("one part several unwinds is not implemented yet")
                }
                else{
                    self.unwind_clause=Some(u);
                }
            },
            Clause::CreateClause(c) => {
                self.create_clauses.push(c);
            },
            Clause::SetClause(s) => {
                self.set_clauses.push(s);
            },
            Clause::DeleteClause(d) => {
                self.delete_clauses.push(d);
            },
            Clause::RemoveClause(r) => {
                self.remove_clauses.push(r);
            },
            Clause::MergeClause(m) => {
                self.merge_clauses.push(m);
            },
            Clause::InqueryCallClause(i) => {
                if self.inquery_call_clause.is_some(){
                    todo!("one part several inquery calls is not implemented yet")
                }
                else{
                    self.inquery_call_clause=Some(i);
                }
            },
            Clause::StandaloneCallClause(s) => {
                if self.standalone_call_clause.is_some(){
                    todo!("one part several standalone calls is not implemented yet")
                }
                else{
                    self.standalone_call_clause=Some(s);
                }
            },
            _ => todo!("not implemented yet"),
        }
    }
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct SingleQuery{
    pub query_parts:Vec<QueryPart>,
}

#[derive(Default)]
pub struct RegularQuery{
    pub single_querys:Vec<SingleQuery>,
    pub is_union_all:bool,
}

impl Debug for RegularQuery{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut query_index=0;
        for single_query in &self.single_querys {
            writeln!(f,"Single Query {} :",query_index);
            query_index+=1;
            let mut part_index=0;
            for query_part in &single_query.query_parts {
                writeln!(f,"  Query Part {} :",part_index);
                part_index+=1;
                for clause in &query_part.clauses {
                    writeln!(f,"{:?}",clause);
                }
                writeln!(f,"    {:?}",query_part.pattern_graph);
                // writeln!(f,"    create pattern graph {:?}",query_part.pattern_graphs.create_pattern_graph);
                // writeln!(f,"    merge pattern graph {:?}",query_part.pattern_graphs.merge_pattern_graph);
                // writeln!(f,"    argument pattern graph {:?}",query_part.pattern_graphs.argument_pattern_graph);
                writeln!(f,"{:?}",query_part.symbol_table);
            }
        }
        return Ok(());
    }
}

#[derive(Debug,Clone,PartialEq,Eq,TryFromPrimitive,IntoPrimitive)]
#[repr(usize)]
pub enum ClauseType{
    NA = 0x0,
    MATCH = 0x1,
    RETURN = 0x2,
    WITH = 0x4,
    UNWIND = 0x8,
    WHERE = 0x10,
    ORDERBY = 0x20,
    CREATE = 0x40,
    DELETE = 0x80,
    SET = 0x100,
    REMOVE = 0x200,
    MERGE = 0x400,
    INQUERYCALL = 0x800,
}
impl Default for ClauseType{
    fn default() -> Self {
        ClauseType::NA
    }
}

#[derive(Clone,PartialEq,Eq)]
pub enum Clause{
    MatchClause(MatchClause),
    ReturnClause(ReturnClause),
    WithClause(WithClause),
    UnwindClause(UnwindClause),
    CreateClause(CreateClause),
    SetClause(SetClause),
    DeleteClause(DeleteClause),
    RemoveClause(RemoveClause),
    MergeClause(MergeClause),
    InqueryCallClause(InqueryCallClause),
    StandaloneCallClause(StandaloneCallClause),
    Never,
}

impl Debug for Clause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MatchClause(arg0) => write!(f,"{:?}",arg0),
            Self::ReturnClause(arg0) => write!(f,"{:?}",arg0),
            Self::WithClause(arg0) => write!(f,"{:?}",arg0),
            Self::UnwindClause(arg0) => write!(f,"{:?}",arg0),
            Self::CreateClause(arg0) => write!(f,"{:?}",arg0),
            Self::SetClause(arg0) => write!(f,"{:?}",arg0),
            Self::DeleteClause(arg0) => write!(f,"{:?}",arg0),
            Self::RemoveClause(arg0) => write!(f,"{:?}",arg0),
            Self::MergeClause(arg0) => write!(f,"{:?}",arg0),
            Self::InqueryCallClause(arg0) => write!(f,"{:?}",arg0),
            Self::StandaloneCallClause(arg0) => write!(f,"{:?}",arg0),
            Self::Never => write!(f, "Never"),
        }
    }
}

impl Default for Clause {
    fn default() -> Self { Clause::Never }
}

impl Clause{
    pub fn to_return(&self)->ReturnClause{
        if let Clause::ReturnClause(r)=self{
            return r.clone();
        }
        else{panic!("not return clause")}
    }
}
//Unwind子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct UnwindClause{
    pub expression:ExprType,
    pub variable:String
}

impl Debug for UnwindClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    UnwindClause:\n");
		write!(f,"      expression：{:?}\n",&self.expression);
		write!(f,"      variable:{}\n",&self.variable);
        std::fmt::Result::Ok(())
    }
}

#[derive(Default,Clone,PartialEq,Eq)]
pub struct MatchClause{
    // pub pattern_graph:PatternGraph,
    pub patterns:Vec<PatternPart>,
    pub where_expr:ExprType,
    pub is_optional:bool,
}

impl Debug for MatchClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    MatchClause:\n");
		write!(f,"      is_optional：{}\n",&self.is_optional);
        write!(f,"      where_expr：{:?}",&self.where_expr);
		//write!(f,"      {:?}\n",self.pattern_graph);
		for pattern_part in &self.patterns {
            write!(f,"           path_variable：{:?}\n",pattern_part.path_variable);
			write!(f,"           node_pattern：{:?}\n",pattern_part.node_pattern);
			write!(f,"           pattern_element_chains：\n");
			for pec in &pattern_part.pattern_element_chains {
				write!(f,"              direction：{:?}\n",pec.rp.direction);
				write!(f,"              detail：{:?}\n",pec.rp.rd);
				write!(f,"              node_pattern：{:?}\n",pec.node_pattern);
			}
		}
        std::fmt::Result::Ok(())
    }
}






//Create子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct CreateClause{
    // pub pattern_graph:PatternGraph,
    pub pattern:Vec<PatternPart>,
}

impl Debug for CreateClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    CreateClause:\n");
		write!(f,"      patterns:\n");
		for pattern_part in &self.pattern {
            write!(f,"         path_variable：{:?}\n",pattern_part.path_variable);
			write!(f,"         node_pattern：{:?}\n",pattern_part.node_pattern);
			write!(f,"         pattern_element_chains：\n");
			for pec in &pattern_part.pattern_element_chains {
				write!(f,"          direction：{:?}\n",pec.rp.direction);
				write!(f,"          detail：{:?}\n",pec.rp.rd);
				write!(f,"          node_pattern：{:?}\n",pec.node_pattern);
                write!(f,"          effective hops：{:?}\n",pec.rp.rd.effective_hops);
			}
		}
        std::fmt::Result::Ok(())
    }
}

//Delete子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct DeleteClause{
    pub vec_expr:Vec<ExprType>
}

impl Debug for DeleteClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    DeleteClause:\n");
		write!(f,"      Expressions:\n");
		for expr in &self.vec_expr {
            write!(f,"        expression：{:?}\n",expr);
		}
        std::fmt::Result::Ok(())
    }
}
//Set子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct SetClause{
    pub vec_set_item:Vec<SetItem>
}

// pub variable:String,
//     pub property_expression:ExprType,
//     pub sign:String,//=或者+=
//     pub expression:ExprType,
//     pub node_labels:Vec<String>
impl Debug for SetClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    SetClause:\n");
		write!(f,"      set_items:\n");
		for set_item in &self.vec_set_item {
            write!(f,"        item：\n");
            write!(f,"          variable：{:?}\n",set_item.variable);
			write!(f,"          property_expression：{:?}\n",set_item.property_expression);
			write!(f,"          sign：{}\n",set_item.sign);
			write!(f,"          expression：{:?}\n",set_item.expression);
            write!(f,"          node_labels：");
            for label in &set_item.node_labels{
                write!(f,"{}  \n",label);
            }
		}
        std::fmt::Result::Ok(())
    }
}

//Remove子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct RemoveClause{
    pub remove_items:Vec<ExprType>
}

impl Debug for RemoveClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    RemoveClause:\n");
		write!(f,"      remove_items:\n");
		for item in &self.remove_items {
            write!(f,"        item：{:?}\n",item);
		}
        std::fmt::Result::Ok(())
    }
}

//Merge子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct MergeClause{
    // pub pattern_graph:PatternGraph,
    pub pattern_part:PatternPart,
    pub match_items:Vec<SetItem>,
    pub create_items:Vec<SetItem>
}

impl Debug for MergeClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    MergeClause:\n");
		write!(f,"      pattern_part:{:?}\n",&self.pattern_part);
        write!(f,"      match_items:\n");
		for set_item in &self.match_items{
            write!(f,"        item：\n");
            write!(f,"          variable：{:?}\n",set_item.variable);
			write!(f,"          property_expression：{:?}\n",set_item.property_expression);
			write!(f,"          sign：{}\n",set_item.sign);
			write!(f,"          expression：{:?}\n",set_item.expression);
            write!(f,"          node_labels：");
            for label in &set_item.node_labels{
                write!(f,"{}  ",label);
            }
            write!(f,"\n");
		}
        write!(f,"      create_items:\n");
		for set_item in &self.create_items{
            write!(f,"        item：\n");
            write!(f,"          variable：{:?}\n",set_item.variable);
			write!(f,"          property_expression：{:?}\n",set_item.property_expression);
			write!(f,"          sign：{}\n",set_item.sign);
			write!(f,"          expression：{:?}\n",set_item.expression);
            write!(f,"          node_labels：");
            for label in &set_item.node_labels{
                write!(f,"{}  ",label);
            }
            write!(f,"\n");
		}
        std::fmt::Result::Ok(())
    }
}

//With子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct WithClause{
    pub projection_body:ProjectionBody,
    pub where_expr:ExprType
}

impl Debug for WithClause{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    WithClause：\n");
        write!(f,"      projection_body：\n");
		write!(f,"        distinct：{}\n",&self.projection_body.distinct);
		write!(f,"        skip：{:?}\n",&self.projection_body.skip);
		write!(f,"        limit：{:?}\n",&self.projection_body.limit);
		write!(f,"        sort：\n");
		for sort_item in &*self.projection_body.sort  {
			write!(f,"          is_asc：{}\n",sort_item.is_asc);
            write!(f,"          index：{:?}\n",sort_item.index);
		}
		write!(f,"        return:\n");
		for return_item in &*self.projection_body.return_items  {
			write!(f,"          as_variable：{}\n",return_item.as_variable);
            write!(f,"          expression：{:?}",return_item.expr);
		}
        write!(f,"        where expression：{:?}",&self.where_expr);
        std::fmt::Result::Ok(())
    }
}
//With子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct ReturnClause{
    pub projection_body:ProjectionBody
}

impl Debug for ReturnClause{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    ReturnClause：\n");
		write!(f,"      distinct：{}\n",&self.projection_body.distinct);
		write!(f,"      skip：{:?}\n",&self.projection_body.skip);
		write!(f,"      limit：{:?}\n",&self.projection_body.limit);
		write!(f,"      sort：\n");
		for sort_item in &*self.projection_body.sort  {
			write!(f,"        is_asc：{}\n",sort_item.is_asc);
            write!(f,"        index：{:?}\n",sort_item.index);
		}
		write!(f,"      return:\n");
		for return_item in &*self.projection_body.return_items  {
			write!(f,"        as_variable：{}\n",return_item.as_variable);
            write!(f,"        expression：{:?}",return_item.expr);
		}
        std::fmt::Result::Ok(())
    }
}


//Standalonecall子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct StandaloneCallClause{
    pub procedure_name:String,
    pub parameters:Vec<ExprType>,
    pub yield_items:Vec<String>
}

impl Debug for StandaloneCallClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    StandaloneCallClause:\n");
		write!(f,"      procedure_name:{}\n",&self.procedure_name);
        write!(f,"      parameters:\n");
		for parameter in &self.parameters {
            write!(f,"        parameter：{:?}\n",parameter);
		}
        write!(f,"      yield_items:\n");
		for item in &self.yield_items {
            write!(f,"        item：{:?}\n",item);
		}
        std::fmt::Result::Ok(())
    }
}
//Inquerycall子句对应的数据结构
#[derive(Default,Clone,PartialEq,Eq)]
pub struct InqueryCallClause{
    pub procedure_name:String,
    pub parameters:Vec<ExprType>,
    pub yield_items:Vec<String>
}

impl Debug for InqueryCallClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"    InqueryCallClause:\n");
		write!(f,"      procedure_name:{}\n",&self.procedure_name);
        write!(f,"      parameters:\n");
		for parameter in &self.parameters {
            write!(f,"        parameter：{:?}\n",parameter);
		}
        write!(f,"      yield_items:\n");
		for item in &self.yield_items {
            write!(f,"        item：{:?}\n",item);
		}
        std::fmt::Result::Ok(())
    }
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct PatternPart{
    pub node_pattern:NodePattern,
    pub pattern_element_chains:Vec<PatternElementChain>,
    pub path_variable:String,
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct PatternElement{
    pub node_pattern:NodePattern,
    pub pattern_element_chains:Vec<PatternElementChain>,
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct PatternElementChain{
    pub rp:RelationshipPattern,
    pub node_pattern:NodePattern
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct NodePattern{
    pub variable:String,
    pub labels:Vec<String>,
    pub properties:HashMap<String,ExprType>,
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct RelationshipPattern{
    pub direction:LinkDirection,
    pub rd:RelationshipDetail
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct RelationshipDetail{
    pub variable:String,
    pub labels:Vec<String>,
    pub properties:HashMap<String,ExprType>,
    pub range_literal:(i64,i64),
    pub effective_hops:Vec<usize>,
}

//oC_ProjectionItem规则对应的数据结构
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct ReturnItem{
    pub expr:ExprType,
    pub as_variable:String,
}

unsafe impl Send for SortItem{}
//oC_SortItem规则对应的数据结构
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct SortItem{
    pub expr:ExprType,//对应return items中的index
    pub is_asc:bool,
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct SortItemIndex{
    pub index:usize,//对应return items中的index
    pub is_asc:bool,
}

//oC_ProjectionBody对应的数据结构
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct ProjectionBody{
    pub distinct:bool,
    pub skip:ExprType,
    pub limit:ExprType,
    pub sort:Vec<SortItemIndex>,
    pub return_items:Vec<ReturnItem>,
}


#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct SetItem{
    pub variable:String,
    pub property_expression:ExprType,
    pub sign:String,//=或者+=
    pub expression:ExprType,
    pub node_labels:Vec<String>
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct ProcedureInvocation{
    pub procedure_name:String,
    pub parameters:Vec<ExprType>
}