use std::{cell::RefCell, rc::Rc, any::Any};
use crate::{typedef::{QueryPart, PatternGraph, SymbolTable, RemoveClause, ExprType, ExprTypeName, RuntimeContext, PropertyValue}, ops::OpState};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpRemove{
    pub op_base:OpBase,
    pub name:String,
    pub symbol_table:SymbolTable,
    pub pattern_graph:PatternGraph,
    pub remove_data:Vec<ExprType>,
}

impl OpRemove{
    pub fn new(query_part:&QueryPart,pattern_graph:&PatternGraph)->Self{
        let mut op_remove=OpRemove::default();
        op_remove.name="remove".to_string();
        op_remove.symbol_table=pattern_graph.symbol_table.clone();
        op_remove.pattern_graph=pattern_graph.clone();
        for clause in &query_part.remove_clauses{
            for item in &clause.remove_items{
                if item.get_type()!=ExprTypeName::Property{todo!("not implemented yet")}
                op_remove.remove_data.push(item.clone());
                op_remove.op_base.modifies.push(item.to_property().0);
            }
        }
        return op_remove;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpRemove:\n"));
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

//remove即将属性set成默认值
impl Ops for OpRemove{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(self.get_children().len()==1);
        let res=self.get_children()[0].initialize(runtime_context);
        if res!=OpResult::Consuming{return OpResult::Depleted;}
        self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        self.op_base.op_state=OpState::UnInitialized;
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.get_children()[0].consume(runtime_context)!=OpResult::Consuming{return OpResult::Depleted;}
        for item in &self.remove_data{
            let variable_name=&item.to_property().0;
            let prop_name=&item.to_property().1;
            if self.op_base.record.borrow().symbol_table.symbols.contains_key(variable_name){
                let index=self.op_base.record.borrow().symbol_table.symbols.get(variable_name).unwrap().id;
                let entry=&mut self.op_base.record.borrow_mut().values[index];
                if entry.is_node(){
                    let vid=entry.to_node().borrow_mut().iterator.get_curr_node().vid;
                    let prop_value=PropertyValue::create_default_by_type(runtime_context.get_vertex_prop_type(vid, prop_name));
                    runtime_context.set_vertex(vid, prop_name, &prop_value);
                }
                else if entry.is_relationship(){
                    let relp=entry.to_relationship().borrow().iterator.curr_relp.clone().expect("relp not exists,cannot remove");
                    let type_=runtime_context.get_edge_prop_type(relp.start_vid,relp.eid,relp.neighbor_vid,prop_name);
                    let prop_value=PropertyValue::create_default_by_type(type_);
                    runtime_context.set_edge(relp.start_vid, relp.eid, relp.neighbor_vid, prop_name, &prop_value);
                }
            }
            else{
                todo!("not implemented yet")
            }
        }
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
        res=space.clone()+&self.name+":[";
        for modify in &self.op_base.modifies{
            res.push_str(modify);
            res.push_str(",");
        }
        if !self.op_base.modifies.is_empty(){res.pop();}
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
        return OpType::Remove;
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