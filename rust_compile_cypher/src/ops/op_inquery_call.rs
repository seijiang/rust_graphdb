use std::{cell::RefCell, rc::Rc, any::Any, string};
use pattern_graph::PatternGraph;

use crate::typedef::{QueryPart, pattern_graph, InqueryCallClause, RuntimeContext, Record, Procedure};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpState};

use crate::typedef::procedure::global_ptable;


//todo：符号表中加入yield对应的变量

#[derive(Default,Clone)]
pub struct OpInqueryCall{
    pub op_base:OpBase,
    pub name:String,
    pub func_name:String,
    pub pattern_graph:PatternGraph,
    pub call_clause:InqueryCallClause,
    pub procedure:Procedure,
    pub buffer:Vec<Rc<RefCell<Record>>>,
    pub yield_idx:Vec<usize>,
}

impl OpInqueryCall{
    pub fn new(query_part:&QueryPart,pattern_graph:&PatternGraph)->Self{
        let mut op_inquery_call=OpInqueryCall::default();
        op_inquery_call.name="inquery_call".to_string();
        op_inquery_call.pattern_graph=pattern_graph.clone();
        op_inquery_call.call_clause=query_part.inquery_call_clause.as_ref().unwrap().clone();
        op_inquery_call.op_base.op_state=OpState::UnInitialized;
        return op_inquery_call;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpInqueryCall:\n"));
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
}

impl Ops for OpInqueryCall{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        let symbol_table=&self.pattern_graph.symbol_table;
        let children=self.op_base.get_children();
        if children.is_empty(){
            self.op_base.record=Rc::new(RefCell::new(Record::new(symbol_table.symbols.len(), symbol_table)));
        }else{
            assert!(children.len()==1);
            let mut child=children[0].clone();
            if child.initialize(runtime_context)!=OpResult::Consuming{
                return OpResult::Error;
            }
            self.op_base.record=child.get_op_base().record.clone();
        }
        //根据符号表中id，依次设置yield idx
        let yieid_items=&self.call_clause.yield_items;
        for yield_item in yieid_items {
            let res=symbol_table.symbols.get(yield_item);
            if res.is_none(){
                panic!("yield item {} is not defined!",yield_item);
            }
            self.yield_idx.push(res.unwrap().id);
        }
        return OpResult::Consuming;
    }


    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.get_children().is_empty(){
            if self.hand_off()==OpResult::Consuming{
                return OpResult::Consuming;
            }
            if self.op_base.op_state==OpState::Depleted{
                return OpResult::Depleted;
            }
            let call=&self.call_clause.clone();
            self.set_func(&call.procedure_name);
            let parameters=self.call_clause.parameters.clone();
            let yield_items=self.call_clause.yield_items.clone();
            (self.procedure.function)(runtime_context,self.op_base.record.clone(),parameters,yield_items,&mut self.buffer);
            self.buffer.reverse();
            //println!("buffer in inquery call:{:?}",self.buffer);
            self.op_base.op_state=OpState::Depleted;
            return self.hand_off();
        }else{
            //孩子不为空
            if self.hand_off()==OpResult::Consuming{
                return OpResult::Consuming;
            }
            let mut child=self.get_children()[0].clone();
            while(child.consume(runtime_context)==OpResult::Consuming){
                let call=&self.call_clause.clone();
                self.set_func(&call.procedure_name);
                let parameters=self.call_clause.parameters.clone();
                let yield_items=self.call_clause.yield_items.clone();

                if self.procedure.separate_txn{
                    todo!()
                }
                (self.procedure.function)(runtime_context,self.op_base.record.clone(),parameters,yield_items,&mut self.buffer);
                self.buffer.reverse();
                if self.hand_off() == OpResult::Consuming{
                    return OpResult::Consuming;
                }
            }
            return OpResult::Depleted;
        }
        return OpResult::Depleted;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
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
        res.push_str(&self.func_name);
        res.push_str("]\n");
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
        return OpType::InqueryCall;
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

impl OpInqueryCall{
    //设置函数名,从全局的表中找到存储过程，并设置结构体内procedure和func_name
    pub fn set_func(&mut self,func_name:&String){
        let p=global_ptable.get_procedure(&func_name.to_ascii_lowercase());
        if p.is_none(){
            panic!("unregistered standalone function: {}",func_name);
        }
        self.procedure=p.unwrap();
        self.func_name=func_name.clone();
    }

    //根据buffer中最后一个record即yield属性的序号，设置传入的record r
    pub fn hand_off(&mut self)->OpResult{
        if self.buffer.is_empty(){
            return OpResult::Depleted;
        }
        let temp_record=self.buffer.last().unwrap();
        for i in 0..self.yield_idx.len() {
            self.op_base.record.borrow_mut().values[self.yield_idx[i]]=temp_record.borrow().values[i].clone();
        }
        self.buffer.pop();
        return OpResult::Consuming;
    }
}