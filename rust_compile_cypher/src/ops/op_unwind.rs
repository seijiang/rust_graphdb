use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{ArithExprNode, SymbolTable, RuntimeContext, Record, PropertyValue, Entry};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpUnwind{
    pub op_base:OpBase,
    pub name:String,
    pub arith_expr:ArithExprNode,
    pub as_variable:String,
    pub symbol_table:SymbolTable,
    pub record_index:usize,
    pub list:Vec<PropertyValue>,
    pub list_index:usize,
}

impl OpUnwind{
    pub fn new(expr:&ArithExprNode,as_variable:&String,symbol_table:&SymbolTable)->Self{
        let mut op_unwind=OpUnwind::default();
        op_unwind.name="unwind".to_string();
        op_unwind.arith_expr=expr.clone();
        op_unwind.as_variable=as_variable.to_string();
        op_unwind.symbol_table=symbol_table.clone();
        op_unwind.op_base.modifies.push(as_variable.clone());
        return op_unwind;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpUnwind:\n"));
    //     res.push_str(&(space.clone()+"  name:"+&self.name+"\n"));
    //     res.push_str(&(space.clone()+"  children:\n"));
    //     for child in self.op_base.children.clone(){
    //         res.push_str(&child.test_print(height));
    //     }
    //     res.push_str(&(space.clone()+"  parent:\n"));
    //     match self.op_base.parent.clone(){
    //         Some(s) => {
    //             res.push_str(&s.test_print(height));
    //         },
    //         None => {res.push_str(&(space.clone()+"    empty\n"));},
    //     }
    //     return res;
    // }
    pub fn handoff(&mut self)->OpResult{
        if self.list_index<self.list.len(){
            self.op_base.record.borrow_mut().values[self.record_index]=Entry::Constant(self.list[self.list_index].clone());
            self.list_index+=1;
            return OpResult::Consuming;
        }
        return OpResult::Depleted;
    }
}

//有两种情况,没孩子和有孩子
//没孩子的unwind是独立的,由常量构成,类似unwind [1,2,3] as a return a;会返回三条记录1,2,3
//有孩子的unwind依赖于孩子,可能会有变量,类似match (n) unwind [1,2,n.id] as a return a;对每个n都会返回3条记录
impl Ops for OpUnwind{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.get_children().len()>1{todo!("not implemented yet")}
        if self.get_children().is_empty(){
            self.op_base.record=Rc::new(RefCell::new(Record::new(self.symbol_table.symbols.len(),&self.symbol_table)));
            let value=self.arith_expr.evaluate(runtime_context, &self.op_base.record.borrow());
            if !value.is_list(){panic!("unwind need list");}
            self.list=value.to_constant().to_list().clone();
            self.list_index=0;
        }
        else{
            let res=self.get_children()[0].initialize(runtime_context);
            if res!=OpResult::Consuming{return res;}
            self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        }
        if !self.symbol_table.symbols.contains_key(&self.as_variable){todo!("not implemented yet")}
        self.record_index=self.symbol_table.symbols.get(&self.as_variable).unwrap().id;
        self.op_base.record.borrow_mut().values[self.record_index]=Entry::Constant(Default::default());
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.handoff()==OpResult::Consuming{return OpResult::Consuming}
        //此时该list消费完毕,如果没有孩子,则结束
        if self.get_children().is_empty(){return OpResult::Depleted;}
        //如果有孩子,继续消费孩子,然后重新获取list
        let mut child=self.get_children()[0].clone();
        if child.consume(runtime_context)==OpResult::Consuming{
            let value=self.arith_expr.evaluate(runtime_context, &child.get_op_base().record.borrow());
            if !value.is_list(){panic!("unwind need list")}
            self.list=value.to_constant().to_list().clone();
            self.list_index=0;
        }
        return self.handoff();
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
        res.push_str(&self.as_variable);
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
        return OpType::Unwind;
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