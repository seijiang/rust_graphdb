use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{RuntimeContext, SymbolTable, Record, runtime_context};

use super::{OpBase,Ops, OpType,OpResult,ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpCartesianProduct{
    pub op_base:OpBase,
    pub name:String,
    pub init:bool,
}

impl OpCartesianProduct{
    pub fn new()->Self{
        let mut op_cartesian_product=OpCartesianProduct::default();
        op_cartesian_product.name="cartesian_product".to_string();
        op_cartesian_product.init=true;
        return op_cartesian_product;
    }

    pub fn pull_from_streams(&mut self,runtime_context:&mut RuntimeContext)->OpResult{
        assert!(self.get_children().len()>1);
        for i in 1..self.get_children().len(){
            let mut child=self.get_children()[i].clone();
            if child.consume(runtime_context)==OpResult::Consuming{
                self.op_base.record.borrow_mut().merge(child.get_op_base().record.clone());
                for j in 0..i{
                    self.get_children()[j].reset_tree(runtime_context);
                }
                for j in 0..i{
                    let mut pre_child=self.get_children()[j].clone();
                    if pre_child.consume(runtime_context)==OpResult::Consuming{
                        self.op_base.record.borrow_mut().merge(pre_child.get_op_base().record.clone());
                    }
                    else{return OpResult::Error;}
                }
                return OpResult::Consuming;
            }
        }
        return OpResult::Depleted;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpCartesianProduct:\n"));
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

impl Ops for OpCartesianProduct{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(!self.get_children().is_empty());
        let mut symbol_table=Option::<SymbolTable>::default();
        for mut child in &mut self.get_children(){
            let res=child.initialize(runtime_context);
            if res!=OpResult::Consuming{return res;}
            if symbol_table.is_none() && !child.get_op_base().record.borrow_mut().symbol_table.is_empty(){
                symbol_table=Some(child.get_op_base().record.borrow_mut().symbol_table.clone());
            }
        }
        if symbol_table.is_none(){panic!("Cartesian Product initialize fail");}
        self.op_base.record=Rc::new(RefCell::new(Record::new(symbol_table.as_ref().unwrap().symbols.len(), &(symbol_table.unwrap()))));
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.init{
            self.init=false;
            for mut child in &mut self.get_children(){
                let res=child.consume(runtime_context);
                if res!=OpResult::Consuming{return res;}
                self.op_base.record.borrow_mut().merge(child.get_op_base().record.clone())
            }
            return OpResult::Consuming;
        }
        let mut child0=self.get_children()[0].clone();
        if child0.consume(runtime_context)==OpResult::Consuming{
            self.op_base.record.borrow_mut().merge(child0.get_op_base().record.clone());
        }
        else{
            let res=self.pull_from_streams(runtime_context);
            if res!=OpResult::Consuming{return res;}
        }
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
        res=space.clone()+&self.name+"\n";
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
        return OpType::CartesianProduct;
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