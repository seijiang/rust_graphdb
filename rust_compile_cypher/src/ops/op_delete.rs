use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{DeleteClause, PatternGraph, QueryPart, RuntimeContext, Record, Entry, PropertyValue, NodeKey, EdgeKey, SymbolNode, SymbolNodeType};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpState};

#[derive(Default,Debug,Clone)]
pub struct OpDelete{
    pub op_base:OpBase,
    pub name:String,
    pub delete_data:Vec<DeleteClause>,
    pub pattern_graph:PatternGraph,
    pub has_grandfather:bool,
    pub delete_nodes:Vec<NodeKey>,
    pub delete_edges:Vec<EdgeKey>,
}

impl OpDelete{
    pub fn new(query_part:&QueryPart,pattern_graph:&PatternGraph)->Self{
        let mut op_delete=OpDelete::default();
        op_delete.name="delete".to_string();
        op_delete.pattern_graph=pattern_graph.clone();
        op_delete.delete_data=query_part.delete_clauses.clone();
        return op_delete;
    }
    
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpDelete:\n"));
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
    pub fn collect_delete_items(&mut self,runtime_context:&mut RuntimeContext){
        for clause in &self.delete_data{
            for item in &clause.vec_expr{
                let name=&item.to_String();
                assert!(self.pattern_graph.symbol_table.symbols.contains_key(name));
                let symbol_node=self.pattern_graph.symbol_table.symbols.get(name).unwrap();
                if symbol_node._type==SymbolNodeType::Node{
                    let node=self.op_base.record.borrow_mut().values[symbol_node.id].to_node();
                    if node.borrow_mut().iterator.get_curr_node().vid>=0{
                        self.delete_nodes.push(NodeKey { vid: node.borrow_mut().iterator.get_curr_node().vid });
                    }
                }
                else if symbol_node._type==SymbolNodeType::Relationship{
                    let relp=self.op_base.record.borrow_mut().values[symbol_node.id].to_relationship();
                    if relp.borrow().iterator.valid{
                        let curr_relp=relp.borrow().get_curr_relp().unwrap().clone();
                        self.delete_edges.push(EdgeKey { eid: curr_relp.eid, src_key: NodeKey { vid: curr_relp.start_vid}, dst_key: NodeKey { vid: curr_relp.neighbor_vid }});
                    }
                }
                else{
                    todo!("delete path not implemented yet");
                }
            }
        }
    }

    pub fn delete(&mut self,runtime_context:&mut RuntimeContext){
        for delete_edge in &self.delete_edges{
            runtime_context.delete_edge(delete_edge);
        }
        for delete_node in &self.delete_nodes{
            runtime_context.delete_vertex(delete_node);
        }
    }

    //如果没有project节点,需要自己创建record
    pub fn create_record(&mut self,runtime_context:&mut RuntimeContext){
        let mut string=String::default();
        string.push_str(&format!("deleted {} vertices,",runtime_context.deleted_vertex));
        string.push_str(&format!("deleted {} edges",runtime_context.deleted_edge));
        self.op_base.record.borrow_mut().values.clear();
        self.op_base.record.borrow_mut().values.push(Entry::Constant(PropertyValue::String(string)));
    }
}

impl Ops for OpDelete{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(self.get_parent().is_some()&&self.get_children().len()==1);
        self.has_grandfather=*runtime_context.updateop_has_grandpa.get("delete").unwrap();
        for child in &mut self.get_children(){
            child.initialize(runtime_context);
        }
        self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        return OpResult::Consuming;
    }
    //将要删掉的项收集起来删掉
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::Depleted{return OpResult::Depleted;}
        while self.get_children()[0].consume(runtime_context)==OpResult::Consuming{
            self.collect_delete_items(runtime_context);
        }
        self.delete(runtime_context);
        if !self.has_grandfather{self.create_record(runtime_context);}
        self.op_base.op_state=OpState::Depleted;
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.op_base.op_state=OpState::UnInitialized;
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
        return OpType::Delete;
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