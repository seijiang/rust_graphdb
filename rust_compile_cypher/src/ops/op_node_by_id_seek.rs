use std::{cell::RefCell, rc::Rc, any::Any};
use symbol_table::SymbolTable;

use crate::typedef::{symbol_table,Node, RuntimeContext, VertexIterator, Record, Entry, IteratorWrapper};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpNodeByIdSeek{
    pub op_base:OpBase,
    pub name:String,
    pub target_vids:Vec<i64>,
    pub node:Rc<RefCell<Node>>,
    pub symbol_table:SymbolTable,
    pub node_record_index:usize,
    pub record_length:usize,
    pub idx:usize,
}

impl OpNodeByIdSeek{
    pub fn new(target_vids:&Vec<i64>,node:Rc<RefCell<Node>>,symbol_table:&SymbolTable)->Self{
        let mut op_node_by_id_seek=OpNodeByIdSeek::default();
        op_node_by_id_seek.name="node_by_id_seek".to_string();
        op_node_by_id_seek.target_vids=target_vids.clone();
        op_node_by_id_seek.node=node.clone();
        op_node_by_id_seek.symbol_table=symbol_table.clone();

        //println!("target ids in node by id seek:{:?}",target_vids);
        
        op_node_by_id_seek.op_base.modifies.push(node.borrow().name.clone());
        assert!(symbol_table.symbols.contains_key(&node.borrow().name));
        op_node_by_id_seek.node_record_index=symbol_table.symbols.get(&node.borrow().name).unwrap().id;
        op_node_by_id_seek.record_length=symbol_table.symbols.len();
        op_node_by_id_seek.idx=0;
        return op_node_by_id_seek;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpNodeByIdSeek:\n"));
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

impl Ops for OpNodeByIdSeek{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        //初始化一个record
        self.op_base.record=Rc::new(RefCell::new(Record::new(self.record_length,&self.symbol_table)));
        self.op_base.record.borrow_mut().values[self.node_record_index]=Entry::Node(self.node.clone());

        // self.it=VertexIterator::new(&runtime_context);
        let cursor_index=self.node.borrow().cursor_index;
        self.node.borrow_mut().iterator=IteratorWrapper::VertexIterator(VertexIterator{ curr_node: Default::default(), valid: false, cursor_index: cursor_index });
        if !self.node.borrow_mut().iterator.initialize(runtime_context){return OpResult::Depleted;}
        // println!("id valid?1:{}",self.it.is_valid(runtime_context));
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        // println!("id valid?:{}",self.node.borrow().iterator.is_valid(runtime_context));
        if !self.node.borrow().iterator.is_valid(runtime_context){return OpResult::Depleted;}
        // println!("id valid:{},{}",self.idx,self.target_vids.len());
        while (self.idx < self.target_vids.len()) {
            if self.node.borrow_mut().iterator.goto(runtime_context,self.target_vids.get(self.idx.clone()).unwrap().clone()){
                self.idx+=1;
                return OpResult::Consuming;
            }
            self.idx+=1;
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
        res.push_str(&space);
        res.push_str("node_by_id_seek:[");
        for vid in &self.target_vids {
            res.push_str(&vid.to_string());
            res.push_str(",");
        }
        res.pop();
        res.push_str("]\n");
        return res;
    }
    fn get_children(&self)->Vec<Rc<RefCell<dyn Ops>>>{
        return self.op_base.children.clone();
    }
    fn get_parent(&self)->Option<Rc<RefCell<dyn Ops>>>{
        return self.op_base.parent.clone();
    }
    fn get_type(&self)->OpType{
        return OpType::NodeByIdSeek;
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

    fn get_self(&self)->Option<Rc<RefCell<dyn Ops>>> {
        todo!()
    }
    


}
