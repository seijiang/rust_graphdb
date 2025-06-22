use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{StandaloneCallClause, QueryPart, RuntimeContext, Procedure, global_ptable, Record, runtime_context};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpState};

#[derive(Default,Clone)]
pub struct OpStandaloneCall{
    pub op_base:OpBase,
    pub name:String,
    pub call_clause:StandaloneCallClause,
    pub procedure:Procedure,
    pub func_name:String,
    pub buffer:Vec<Rc<RefCell<Record>>>,
}

impl OpStandaloneCall{
    pub fn new(query_part:&QueryPart)->Self{
        let mut op_standalone_call=OpStandaloneCall::default();
        op_standalone_call.name="standalone_call".to_string();
        op_standalone_call.call_clause=query_part.standalone_call_clause.as_ref().unwrap().clone();
        op_standalone_call.func_name=query_part.standalone_call_clause.as_ref().unwrap().procedure_name.clone();
        return op_standalone_call;
    }
    //设置函数名,从全局的表中找到存储过程，并设置结构体内procedure和func_name
    pub fn set_func(&mut self,func_name:&String){
        let p=global_ptable.get_procedure(&func_name.to_ascii_lowercase());
        if p.is_none(){
            panic!("unregistered standalone function: {}",func_name);
        }
        self.procedure=p.unwrap();
        self.func_name=func_name.clone();
    }
    pub fn handoff(&mut self,runtime_context:&mut RuntimeContext)->OpResult{
        if self.buffer.is_empty(){
            return OpResult::Depleted;
        }
        let temp_record=self.buffer.last().unwrap();
        for i in 0..runtime_context.result_info.header.columns.len() {
            match runtime_context.result_info.header.columns[i]._type{
                _ => self.op_base.record.borrow_mut().values[i]=temp_record.borrow().values[i].clone(),
                crate::typedef::ResultElementType::Node => todo!(),
                crate::typedef::ResultElementType::Relationship => todo!(),
                crate::typedef::ResultElementType::Path => todo!(),
                crate::typedef::ResultElementType::List => todo!(),
                crate::typedef::ResultElementType::Map => todo!(),
                crate::typedef::ResultElementType::Field => todo!(),
                crate::typedef::ResultElementType::GraphElement => todo!(),
                crate::typedef::ResultElementType::Collection => todo!(),
                crate::typedef::ResultElementType::Any => todo!(),
            }
        }
        self.buffer.pop();
        return OpResult::Consuming;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpStandaloneCall:\n"));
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

impl Ops for OpStandaloneCall{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::UnInitialized{
            self.op_base.op_state=OpState::Consuming;
            let func_name=self.func_name.clone();
            self.set_func(&func_name);
            let parameters=self.call_clause.parameters.clone();
            let yield_items=self.call_clause.yield_items.clone();
            (self.procedure.function)(runtime_context,Default::default(),parameters,yield_items,&mut self.buffer);
            self.op_base.record=Rc::new(RefCell::new(Record::new(runtime_context.result_info.header.columns.len(),&Default::default())));
        }
        if self.handoff(runtime_context)!=OpResult::Consuming{return OpResult::Depleted;}
        return OpResult::Consuming;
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
        return OpType::StandaloneCall;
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