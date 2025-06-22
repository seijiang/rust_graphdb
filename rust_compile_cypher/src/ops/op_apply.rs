use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{PatternGraph, RuntimeContext, runtime_context};

use super::{OpBase,Ops, OpType, OpArgument,ForRRDOps,OpResult, OpState};

#[derive(Debug,Clone)]
pub struct OpApply{
    pub op_base:OpBase,
    pub name:String,
    pub argument:Rc<RefCell<dyn Ops>>,
    pub pattern_graph:PatternGraph,
    pub lhs:Option<Rc<RefCell<dyn Ops>>>,
    pub rhs:Option<Rc<RefCell<dyn Ops>>>,
}



impl OpApply{
    pub fn new(arg:Rc<RefCell<dyn Ops>>,pattern_graph:&PatternGraph)->Self{
        if arg.get_type()!=OpType::Argument{panic!("not argument");}
        let op_apply=OpApply { op_base: OpBase::default(), name: "apply".to_string(), argument: arg.clone(), pattern_graph: pattern_graph.clone(), lhs: None, rhs: None };
        return op_apply;
    }

    //rhs是这一part,lhs是上一part
    pub fn pull_from_lhs(&mut self,runtime_context:&mut RuntimeContext)->OpResult{
        let res=self.lhs.clone().unwrap().consume(runtime_context);
        if res!=OpResult::Consuming{return res;}
        self.rhs.clone().unwrap().reset_tree(runtime_context);
        return OpResult::Consuming;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpApply:\n"));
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

impl Ops for OpApply{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(self.get_children().len()==2);
        //左边是前一part,右边有argument
        self.lhs=Some(self.get_children()[1].clone());
        self.rhs=Some(self.get_children()[0].clone());

        let res=self.lhs.as_mut().unwrap().initialize(runtime_context);
        if(res!=OpResult::Consuming){return res;}
        self.argument.borrow_mut().as_any().downcast_mut::<OpArgument>().unwrap().receive(self.lhs.clone().unwrap().get_op_base().record.clone(), &self.pattern_graph);
        let res=self.rhs.as_mut().unwrap().initialize(runtime_context);
        if(res!=OpResult::Consuming){return res;}
        self.op_base.record=self.rhs.clone().unwrap().get_op_base().record.clone();
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::Depleted{return OpResult::Depleted;}
        if self.op_base.op_state==OpState::UnInitialized{
            if self.pull_from_lhs(runtime_context)!=OpResult::Consuming{
                self.op_base.op_state=OpState::Depleted;
                return OpResult::Depleted;
            }
            self.op_base.op_state=OpState::Consuming;
        }

        let mut res=self.rhs.clone().unwrap().consume(runtime_context);
        // println!("res:{:?}",res);
        while res!=OpResult::Consuming{
            if self.pull_from_lhs(runtime_context)!=OpResult::Consuming{
                self.op_base.op_state=OpState::Depleted;
                return OpResult::Depleted;
            }
            res=self.rhs.clone().unwrap().consume(runtime_context);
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
        return OpType::Apply;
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