use std::{cell::RefCell, rc::Rc, any::Any, vec::IntoIter};
use crate::typedef::{Node, SymbolTable,RuntimeContext,VertexIterator, Property, PropertyType, PropertyValue, Entry, Record, NodeKey, NodeValue, IteratorWrapper};
use lmdb_rs::{core::CursorIterator, CursorIter, EnvBuilder,DbFlags,Database, Environment, DbHandle, Transaction};
use super::{OpBase,Ops, OpType,OpResult,ForRRDOps, OpState};

#[derive(Default,Debug)]
pub struct OpAllNodeScanDynamic{
    pub op_base:OpBase,
    pub name:String,
    pub node:Rc<RefCell<Node>>,
    pub symbol_table:SymbolTable,
    pub alias:String,//node变量名字
    pub node_record_index:usize,//symbol_table中alias所在的index
    pub record_length:usize,//symbol_table中symbols大小
    // pub iterator:VertexIterator<'a>,
    // pub it:VertexIterator,
    pub comsuming:bool,
}

impl OpAllNodeScanDynamic{
    pub fn new(node:Rc<RefCell<Node>>,symbol_table:&SymbolTable)->Self{
        let mut op_all_node_scan_dynamic=OpAllNodeScanDynamic::default();
        op_all_node_scan_dynamic.name="all_node_scan_dynamic".to_string();
        op_all_node_scan_dynamic.symbol_table=symbol_table.clone();
        
        op_all_node_scan_dynamic.alias=node.borrow().name.clone();
        op_all_node_scan_dynamic.node=node.clone();
        op_all_node_scan_dynamic.op_base.modifies.push(node.borrow().name.clone());
        assert!(symbol_table.symbols.contains_key(&node.borrow().name));
        op_all_node_scan_dynamic.node_record_index=symbol_table.symbols.get(&node.borrow().name).unwrap().id;
        op_all_node_scan_dynamic.record_length=symbol_table.symbols.len();
        return op_all_node_scan_dynamic;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpAllNodeScanDynamic:\n"));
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

impl Ops for OpAllNodeScanDynamic{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        self.node.borrow_mut().iterator=IteratorWrapper::VertexIterator(Default::default());
        let cursor_index=self.node.borrow().cursor_index;
        self.node.borrow_mut().iterator.set_cursor_index(cursor_index as i32);
        let res=self.get_children()[0].initialize(runtime_context);
        if res!=OpResult::Consuming{return res;}
        
        self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        self.op_base.record.borrow_mut().values[self.node_record_index]=Entry::Node(self.node.clone());
        self.comsuming=false;

        if !self.node.borrow_mut().iterator.initialize(runtime_context){return OpResult::Depleted;}

        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::UnInitialized{
            if self.get_children()[0].consume(runtime_context)!=OpResult::Consuming{
                return OpResult::Depleted;
            }
            self.op_base.op_state=OpState::Consuming;
        }
        else{      
            if !self.node.borrow_mut().iterator.is_valid(runtime_context){return OpResult::Depleted;}
            if !self.node.borrow_mut().next(runtime_context){return OpResult::Depleted;}
            if !self.node.borrow_mut().iterator.is_valid(runtime_context){return OpResult::Depleted;}
        }
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.op_base.op_state=OpState::UnInitialized;
        if complete{
            *(self.op_base.record.borrow_mut())=Record::default();
        }
        self.node.borrow_mut().iterator.initialize(runtime_context);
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
        res.push_str(&self.alias);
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
        return OpType::AllNodeScanDynamic;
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
