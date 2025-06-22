use std::{cell::RefCell, rc::Rc, any::Any, collections::HashMap};
use crate::typedef::{symbol_table::SymbolTable, SymbolNodeType, SymbolNodeScope, RuntimeContext, Record, PatternGraph, Entry, PropertyValue, Derivation};

use super::{OpBase,Ops, OpType,OpResult, OpState, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpArgument{
    pub op_base:OpBase,
    pub name:String,
    pub symbol_table:SymbolTable,
    pub args:Vec<Arg>,
    pub pre_part_record:Rc<RefCell<Record>>,//上一个part的record
    pub pattern_graph:PatternGraph,//上一个part的pattern graph
}

#[derive(Default,Debug,Clone)]
pub struct Arg{
    pub alias:String,//在symbol_table中的名字
    pub index:i64,//在symbol_table中的id
    pub symbol_type:SymbolNodeType,
}

impl OpArgument{
    pub fn new(symbol_table:&SymbolTable)->Self{
        let mut op_argument=OpArgument::default();
        op_argument.name="argument".to_string();
        op_argument.symbol_table=symbol_table.clone();
        let mut ordered_alias=HashMap::<i64,(String,SymbolNodeType)>::default();
        for symbol in &symbol_table.symbols{
            if symbol.1.scope==SymbolNodeScope::Argument{
                // println!("symbol_node:{:?}",symbol.1);
                ordered_alias.insert(symbol.1.id as i64, (symbol.0.clone(),symbol.1._type.clone()));
            }
        }
        for alias in ordered_alias{
            op_argument.args.push(Arg { alias: alias.1.0.clone(), index: alias.0, symbol_type: alias.1.1 });
            op_argument.op_base.modifies.push(alias.1.0.clone());
        }
        return op_argument;
    }

    pub fn receive(&mut self,pre_part_record:Rc<RefCell<Record>>,pattern_graph:&PatternGraph){
        self.pre_part_record=pre_part_record.clone();
        self.pattern_graph=pattern_graph.clone();
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpArgument:\n"));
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

impl Ops for OpArgument{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        self.op_base.record=Rc::new(RefCell::new(Record::new(self.symbol_table.symbols.len(),&self.symbol_table)));
        // self.op_base.record.SetParameter(runtime_context.param_tab);
        for arg in &self.args{
            if arg.symbol_type==SymbolNodeType::Node{
                // println!("arg:{:?}",arg);
                let node=self.pattern_graph.get_node_by_name(&arg.alias);
                assert!(node.is_some());
                self.op_base.record.borrow_mut().values[arg.index as usize]=Entry::Node(node.unwrap().clone());
            }
            else if arg.symbol_type==SymbolNodeType::Relationship{
                let relp=self.pattern_graph.get_relp_by_name(&arg.alias);
                assert!(relp.is_some());
                self.op_base.record.borrow_mut().values[arg.index as usize]=Entry::Relationship(relp.unwrap().clone());
            }
            else if arg.symbol_type==SymbolNodeType::Constant{}
            else{todo!("not implemented yet");}
        }
        // println!("end");
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::Depleted{return OpResult::Depleted;}
        for arg in &self.args{
            let input=&mut self.pre_part_record.borrow_mut().values[arg.index as usize];
            // let mut value=&mut self.op_base.record.borrow_mut().values[arg.index as usize];
            match input{
                Entry::Constant(constant) => {
                    self.op_base.record.borrow_mut().values[arg.index as usize]=Entry::Constant(constant.clone()).clone();
                },
                Entry::Node(node) => {
                    // if node.borrow().derivation==Derivation::MATCHED{
                    //     let vid=node.borrow_mut().pull_vid(runtime_context);
                    //     self.op_base.record.borrow_mut().values[arg.index as usize].to_node().borrow_mut().push_vid(vid, runtime_context);
                    // }
                    // else{
                    self.op_base.record.borrow_mut().values[arg.index as usize].to_node().borrow_mut().iterator.set_curr_node(&node.borrow().iterator.get_curr_node());
                    // }
                },
                Entry::Relationship(relp) => {
                    if !relp.borrow().iterator.valid{todo!("argument relationship not implemented yet")}
                    // if relp.borrow().derivation==Derivation::MATCHED{
                    //     let curr_relp=relp.borrow().get_curr_relp().unwrap();
                    //     self.op_base.record.borrow_mut().values[arg.index as usize].to_relationship().borrow_mut().goto(runtime_context,curr_relp.start_vid, curr_relp.eid, curr_relp.neighbor_vid)
                    // }
                    // else{
                    self.op_base.record.borrow_mut().values[arg.index as usize].to_relationship().borrow_mut().iterator.curr_relp=relp.borrow().get_curr_relp();
                    // }
                },
                Entry::Never => todo!(),
            }
        }
        self.op_base.op_state=OpState::Depleted;
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        if complete{
            *(self.op_base.record.borrow_mut())=Record::default();
        }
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
        for arg in &self.args{
            res.push_str(&arg.alias);
            res.push_str(",");
        }
        if !self.args.is_empty(){res.pop();}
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
        return OpType::Argument;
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