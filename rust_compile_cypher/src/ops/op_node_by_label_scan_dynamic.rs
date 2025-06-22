use std::{cell::RefCell, rc::Rc, any::Any, collections::HashSet};
use crate::typedef::{SymbolTable, RuntimeContext, LabelVertexIterator, Entry, IteratorWrapper, Node, Record};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpNodeByLabelScanDynamic{
    pub op_base:OpBase,
    pub name:String,
    pub node:Rc<RefCell<Node>>,
    pub symbol_table:SymbolTable,
    pub node_record_index:usize,
    pub record_length:usize,
    //pub it:LabelVertexIterator,
    pub alias:String,
    pub consuming:bool,
}

impl OpNodeByLabelScanDynamic{
    pub fn new(node:Rc<RefCell<Node>>,symbol_table:&SymbolTable)->Self{
        let mut op_node_by_label_scan_dynamic=OpNodeByLabelScanDynamic::default();
        op_node_by_label_scan_dynamic.name="node_by_label_scan_dynamic".to_string();
        op_node_by_label_scan_dynamic.node=node.clone();
        op_node_by_label_scan_dynamic.symbol_table=symbol_table.clone();
        
        //todo:参数node使用borrow会报错，目前暂时使用borrow_mut.
        op_node_by_label_scan_dynamic.op_base.modifies.push(node.borrow_mut().name.clone());
        assert!(symbol_table.symbols.contains_key(&node.borrow_mut().name));
        op_node_by_label_scan_dynamic.node_record_index=symbol_table.symbols.get(&node.borrow_mut().name).unwrap().id;
        op_node_by_label_scan_dynamic.record_length=symbol_table.symbols.len();
        //todo:node中添加别名
        op_node_by_label_scan_dynamic.alias=node.borrow_mut().name.clone();
        return op_node_by_label_scan_dynamic;
    }

    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpNodeByLabelScanDynamic:\n"));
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

impl Ops for OpNodeByLabelScanDynamic{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        //初始化record为孩子节点的record，长度为符号表长度。符号对应的entry根据符号id进行索引
        assert!(!self.get_children().is_empty());
        let child=self.get_children().get(0).unwrap().clone();
        let res=child.borrow_mut().initialize(runtime_context);
        if(res!=OpResult::Consuming) {
            return res;
        }
        self.op_base.record=child.borrow_mut().get_op_base().record.clone();
        self.op_base.record.borrow_mut().values[self.node_record_index]=Entry::Node(self.node.clone());

        let labels=self.node.borrow_mut().labels.clone().into_iter().collect::<HashSet<String>>();
        //初始化node的迭代器
        let cursor_index=self.node.borrow().cursor_index;
        self.node.borrow_mut().iterator=IteratorWrapper::LabelVertexIterator(LabelVertexIterator{ curr_node: Default::default(), cursor_index: cursor_index, labels,valid:false });
        if !self.node.borrow_mut().iterator.initialize(runtime_context){
            return OpResult::Depleted;
        };
        return OpResult::Consuming;
    }
    //从孩子中获取record，并在对应符号的索引上修改entry为迭代器获取的node
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if !self.node.borrow_mut().iterator.is_valid(runtime_context){return OpResult::Depleted;}
        let child=self.get_children().get(0).unwrap().clone();
        if(child.borrow_mut().get_type() !=OpType::Argument){
            todo!();
        }
        if(!self.consuming){
            //第一次进行consume需要孩子的进行consume，初始化本节点的record
            let res=child.borrow_mut().consume(runtime_context);
            if(res!=OpResult::Consuming){
                return res;
            }
            self.consuming=true;
        }else{
            self.node.borrow_mut().iterator.next(runtime_context);
            if !self.node.borrow_mut().iterator.is_valid(runtime_context){
                return OpResult::Depleted;
            }
        }
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.consuming=false;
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
        let mut res=space.clone();
        res.push_str("node_by_label_scan_dynamic:[");
        res.push_str(&self.alias);
        res.push_str(":");
        for label in &self.node.borrow_mut().labels {
            res.push_str(label);
            res.push_str(",");
        }
        res.pop();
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
        return OpType::NodeByLabelScanDynamic;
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
