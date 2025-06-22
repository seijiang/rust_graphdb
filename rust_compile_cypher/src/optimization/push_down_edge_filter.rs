// use std::{cell::RefCell, rc::Rc};
// use crate::{ops::ForRRDOps,execution_plan::ExecutionPlan, ops::{Ops, OpType, OpFilter, OpAllNodeScan, OpNodeByLabelScan, OpNodeIndexSeek, OpExpandAll}, typedef::{PropertyValue, Node, SymbolTable, FilterType, Filter, LogicalOp, RangeFilter, CompareOp, Property, PropertyType}};

// impl ExecutionPlan{
// /*
//  * MATCH (n)-[hascreator:postHasCreator]->(m) WHERE hascreator.creationDate < 20111217 AND m.id >
//  * 1000 RETURN n;
//  *
//  * Plan before optimization:
//  *      Filter [{edge.condition < int64}]
//  *          Expand(All) [a <-- b]
//  *
//  * Plan after optimization:
//  *          Expand(All) [a <-- b, EdgeFilter (edge.condition < int64)]
//  */
//     pub fn push_down_edge_filter(&mut self){
//         let mut op_expand_all:OpExpandAll=Default::default();
//         let mut op_filter:OpFilter=Default::default();

//     }

//     pub fn find_edge_filter(root:Rc<RefCell<dyn Ops>>,op_filter:&mut Rc<RefCell<OpFilter>>,op_expand_all:&mut Rc<RefCell<OpExpandAll>>){
//         if root.get_type()==OpType::Filter && root.get_children().len()==1
//             && root.get_children()[0].get_type()==OpType::ExpandAll{
//                 *op_filter=root.clone();
//                 *op_expand_all=root.get_children()[0].clone().;
//                 let src_name=op_expand_all.borrow().start.borrow().name.clone();
//                 let relp_name=op_expand_all.borrow().relp.borrow().name.clone();
//                 let dst_name=op_expand_all.borrow().neighbor.borrow().name.clone();
//                 let filter_aliases=op_filter.borrow().filter.borrow().alias().clone();
//                 if op_filter.borrow().filter.borrow().contain_alias(vec![src_name,relp_name])&&op_filter.borrow().filter.borrow().is_logical_op_only_and(){

//                 }
//             }
//     }
// }