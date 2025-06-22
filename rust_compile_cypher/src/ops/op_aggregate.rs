use std::{cell::RefCell, rc::Rc, any::{Any, TypeId}, collections::HashMap};

use crate::{typedef::{QueryPart, SymbolTable, ResultSetHeader, ProjectionBody, ArithExprNode, ExprType,Entry,RuntimeContext, Record, runtime_context, Group, ArithOpMath, ArithOpAggFunc, FinalEntry}, ops::OpState};

use super::{OpBase,Ops, OpType,OpResult,ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpAggregate{
    pub op_base:OpBase,
    pub name:String,
    pub symbol_table:SymbolTable,
    pub result_header:ResultSetHeader,
    pub item_names:Vec<String>,
    pub aggregated_exprs:Vec<ArithExprNode>,
    pub none_aggregated_exprs:Vec<ArithExprNode>,
    pub curr_group_key:Vec<FinalEntry>,//以return items里不含aggregate的部分的集合为一个group,将这个group转化成String作为key
    pub group_map:HashMap<String,Rc<RefCell<Group>>>,
    pub groups:Vec<Rc<RefCell<Group>>>,
    pub group_map_index:usize,
}

impl OpAggregate{
    pub fn new(query_part:&QueryPart,symbol_table:&SymbolTable,result_header:&ResultSetHeader)->Self{
        let mut op_aggregate=OpAggregate::default();
        op_aggregate.name="aggregate".to_string();
        op_aggregate.symbol_table=symbol_table.clone();
        op_aggregate.result_header=result_header.clone();
        op_aggregate.build_arithmetic_expr(query_part);
        return op_aggregate;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpAggregate:\n"));
    //     res.push_str(&(space.clone()+"  name:"+&self.name+"\n"));
    //     res.push_str(&(space.clone()+"  children:\n"));
    //     for child in self.op_base.children.clone(){
    //         child.borrow_mut().test_print(height);
    //     }
    //     res.push_str(&(space.clone()+"  parent:\n"));
    //     match self.op_base.parent.clone(){
    //         Some(s) => {
    //             s.borrow_mut().test_print(height);
    //         },
    //         None => {res.push_str(&(space.clone()+"    empty\n"));},
    //     }
    //     return res;
    // }
    pub fn build_arithmetic_expr(&mut self,query_part:&QueryPart){
        let mut projection_body=&ProjectionBody::default();
        if query_part.return_clause.is_some(){
            projection_body=&(query_part.return_clause.as_ref().unwrap().projection_body);
        }
        else{
            projection_body=&(query_part.with_clause.as_ref().unwrap().projection_body);
        }
        let return_items=&projection_body.return_items;
        for item in return_items{
            let expr=&item.expr;
            let variable=&item.as_variable;
            let arith_node=ArithExprNode::new(expr,&self.symbol_table);
            if arith_node.contains_aggregation(){
                self.aggregated_exprs.push(arith_node);
                if !variable.is_empty(){
                    self.op_base.modifies.push(variable.clone());
                    self.item_names.push(variable.clone());
                }
                else{
                    self.item_names.push(expr.to_String());
                }
            }
            else{
                self.none_aggregated_exprs.push(arith_node);
                if !variable.is_empty(){
                    self.item_names.push(variable.clone());
                }
                else{
                    self.item_names.push(expr.to_String());
                }
                
            }
            self.curr_group_key.resize(self.none_aggregated_exprs.len(), FinalEntry::default());
        }

    }

    pub fn compute_group_key(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->String{
        for i in 0..self.none_aggregated_exprs.len(){
            self.curr_group_key[i]=self.none_aggregated_exprs[i].evaluate(runtime_context, record).to_final_entry();
        }
        return format!("{:?}",self.curr_group_key);
    }

    //对于含aggregate的return item,只支持单个aggregate函数和Math类型的arith_expr_node
    //math类型的arith_expr_node每个成员不能是变量(变量即在symboltable中且类型不为constant)
    //对于聚集函数需要有一个组,一个组里会有多个结果,根据聚集函数将多个结果合并成一个结果
    //分组根据return items里不含聚集函数的items分,这些items全部相同则聚集函数为同一组
    pub fn aggregate_record(&mut self,runtime_context:&mut RuntimeContext,record:Rc<RefCell<Record>>){
        let group_key_str=self.compute_group_key(runtime_context, &record.borrow());
        if !self.group_map.contains_key(&group_key_str){
            let mut group=Group::default();
            group.key=self.curr_group_key.clone();
            for arith_expr in &self.aggregated_exprs{
                group.arith_exprs.push(arith_expr.clone());
            }
            self.group_map.insert(group_key_str.clone(), Rc::new(RefCell::new(group)));
        }
        // let group=(self.group_map.get(&group_key_str).expect("impossible"));
        // let arith_exprs=&mut group.arith_exprs;
        let group=self.group_map.get(&group_key_str).unwrap().clone();
        for arith_expr in &mut group.borrow_mut().arith_exprs{
            arith_expr.aggregate(runtime_context, &record.borrow());
        }
    }

    //每个group执行一次
    pub fn hand_off(&mut self,runtime_context:&mut RuntimeContext)->OpResult{
        if self.op_base.op_state!=OpState::Consuming{return OpResult::Depleted;}
        if self.groups.len()<=self.group_map_index{return OpResult::Depleted;}
        let mut non_agg_idx=0;
        let mut agg_idx=0;
        for column in &self.result_header.columns{
            if column.aggregated{
                let group=self.groups[self.group_map_index].clone();
                let agg_expr=&mut group.borrow_mut().arith_exprs[agg_idx];
                agg_expr.reduce(runtime_context);
                if !(agg_expr.is_aggregate())&&!(agg_expr.is_math()){todo!("aggregate not implemented yet")}
                if agg_expr.is_math(){
                    for child in &*agg_expr.to_op().to_math().children{
                        if child.is_aggregate(){continue;}
                        if !child.is_opreand(){todo!("aggregate not implemented yet");}
                        if child.to_operand().is_variadic(){todo!("not implemented yet");}
                    }
                }
                let record=self.get_children()[0].get_op_base().record.clone();
                self.op_base.record.borrow_mut().values[non_agg_idx+agg_idx]=agg_expr.evaluate(runtime_context, &record.borrow());
                agg_idx+=1;
            }
            else{
                self.op_base.record.borrow_mut().values[non_agg_idx+agg_idx]=self.groups[self.group_map_index].borrow().key[non_agg_idx].clone().to_entry();
                non_agg_idx+=1;
            }
        }
        self.group_map_index+=1;
        return OpResult::Consuming;
    }
}

impl Ops for OpAggregate{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(!self.get_children().is_empty());
        let res=self.get_children()[0].initialize(runtime_context);
        if res!=OpResult::Consuming{return res;}
        self.op_base.record=Rc::new(RefCell::new(Record::new(self.result_header.columns.len(), &SymbolTable::default())));
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::UnInitialized{
            while(self.get_children()[0].consume(runtime_context)==OpResult::Consuming){
                self.aggregate_record(runtime_context, self.get_children()[0].get_op_base().record.clone());
            }
            self.group_map_index=0;
            for group in &self.group_map{
                self.groups.push(group.1.clone());
            }
            self.group_map.clear();
            self.op_base.op_state=OpState::Consuming;
        }
        return self.hand_off(runtime_context);
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        if complete{
            self.op_base.op_state=OpState::UnInitialized;
        }
        return OpResult::Consuming;
    }

    fn dump_tree(&self,mut res:String,height:i64)->String{
        // if self.op_base.op_type==OpType::Never{
        //     return res;
        // }
        let mut i=0;
        let mut space="".to_string();
        for i in 0..height{
            space.push_str("  ");
        }
        // str.borrow_mut().push_str(&space);
        // str.borrow_mut().push_str(root.borrow().get_name());
        // str.borrow_mut().push_str("\n");
        res.push_str(&self.dump_node(height));
        for child in self.get_children() {
            res.push_str(&child.borrow_mut().dump_tree(String::default(),height+1));
        }
        return res;
    }
    fn dump_node(&self,height:i64)->String{
        let mut space="".to_string();
        for i in 0..height{
            space.push_str("  ");
        }
        let mut res=String::default();
        res=space.clone()+&self.name+":[";
        for item_name in &self.item_names{
            res.push_str(item_name);
            res.push_str(",");
        }
        if !self.item_names.is_empty(){res.pop();}
        res+="]\n";
        return res;
    }
    fn get_self(&self)->Option<Rc<RefCell<dyn Ops>>> {
        if self.get_children().is_empty(){return None;}
        return self.get_children()[0].get_parent();
    }
    fn get_children(&self)->Vec<Rc<RefCell<dyn Ops>>>{
        return self.op_base.children.clone();
    }
    fn get_parent(&self)->Option<Rc<RefCell<dyn Ops>>>{
        return self.op_base.parent.clone();
    }
    fn get_type(&self)->OpType{
        return OpType::Aggregate;
    }
    fn get_modifies(&self)->Vec<String>{
        return self.op_base.modifies.clone();
    }
    fn get_op_base(&self)->OpBase {
        return self.op_base.clone();
    }
    fn is_scan(&self)->bool {
        let op_type=self.get_type();
        return op_type==OpType::AllNodeScan ||op_type==OpType::NodeByLabelScan
        || op_type==OpType::NodeIndexSeek ||op_type==OpType::Argument;
    }
    fn is_dynamic_scan(&self)->bool {
        let op_type=self.get_type();
        return op_type==OpType::AllNodeScanDynamic ||op_type==OpType::NodeByLabelScanDynamic
        || op_type==OpType::NodeIndexSeekDynamic;
    }

    fn is_stream_root(&self)->bool{
        let op_type=self.get_type();
        return op_type==OpType::Project ||op_type==OpType::Aggregate 
        || op_type==OpType::Create ||op_type==OpType::Delete ||op_type==OpType::Set;
    }
    // fn test_print(&self,height:i64)->String{

    // }
    fn add_child(&mut self,op_parent:Rc<RefCell<dyn Ops>>,op_child:Rc<RefCell<dyn Ops>>){
        self.op_base.children.push(op_child.clone());
        op_child.borrow_mut().set_parent(op_parent.clone());
    }
    fn set_parent(&mut self,op_parent:Rc<RefCell<dyn Ops>>){
        self.op_base.parent=Some(op_parent.clone());
    }
    fn remove_child(&mut self,op_child:Rc<RefCell<dyn Ops>>){
        let mut index=0;
        for child in &self.op_base.children{
            if Rc::ptr_eq(&child, &op_child) {break;}
            else {index+=1;}
        }
        self.op_base.children.remove(index);
        op_child.borrow_mut().remove_parent();
    }
    fn remove_child_by_index(&mut self,index:usize){
        let mut child=self.op_base.children[index].clone();
        child.borrow_mut().remove_parent();
        self.op_base.children.remove(index);

    }
    fn remove_parent(&mut self){
        self.op_base.parent=None;
    }
    fn push_in_between(&mut self,op_parent:Rc<RefCell<dyn Ops>>,op_new_child:Rc<RefCell<dyn Ops>>){
        for child in self.get_children(){
            self.remove_child(child.clone());
            op_new_child.borrow_mut().add_child(op_new_child.clone(),child.clone());
        }
        self.op_base.children=Default::default();
        self.add_child(op_parent.clone(),op_new_child.clone());
    }

    //向下转型
    fn as_any(&mut self) -> &mut dyn Any {
        self
    }
    



}