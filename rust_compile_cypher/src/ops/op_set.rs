use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{SetItem,PatternGraph, SetClause, QueryPart, RuntimeContext, runtime_context, SymbolNodeType, ExprType, ArithExprNode, Entry, PropertyValue};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpStandaloneCall, OpState};

#[derive(Default,Debug,Clone)]
pub struct OpSet{
    pub op_base:OpBase,
    pub name:String,
    pub pattern_graph:PatternGraph,
    pub set_data:Vec<SetItem>,
    pub has_grandfather:bool,
}

impl OpSet{
    pub fn new(query_part:&QueryPart,pattern_graph:&PatternGraph)->Self{
        let mut op_set=OpSet::default();
        op_set.name="set".to_string();
        op_set.pattern_graph=pattern_graph.clone();
        for clause in &query_part.set_clauses{
            for set_item in &clause.vec_set_item{
                op_set.set_data.push(set_item.clone());
            }
        }
        return op_set;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpSet:\n"));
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
    pub fn set_vertex(&self,runtime_context:&mut RuntimeContext,variable_name:&String,prop_name:&String,rhs_expr:&ExprType){
        let mut arith_node=ArithExprNode::new(rhs_expr, &self.op_base.record.borrow().symbol_table);
        let value=arith_node.evaluate(runtime_context, &self.op_base.record.borrow()).to_constant().clone();
        if value.is_list(){todo!("list set not implemented yet")}
        let index=self.op_base.record.borrow().symbol_table.symbols.get(variable_name).unwrap().id;
        let vid=self.op_base.record.borrow_mut().values[index].to_node().borrow_mut().iterator.get_curr_node().vid;
        runtime_context.set_vertex(vid,prop_name, &value);

    }
    pub fn set_edge(&self,runtime_context:&mut RuntimeContext,variable_name:&String,prop_name:&String,rhs_expr:&ExprType){
        let mut arith_node=ArithExprNode::new(rhs_expr, &self.op_base.record.borrow().symbol_table);
        let value=arith_node.evaluate(runtime_context, &self.op_base.record.borrow()).to_constant().clone();
        if value.is_list(){todo!("list set not implemented yet")}
        let index=self.op_base.record.borrow().symbol_table.symbols.get(variable_name).unwrap().id;
        let relp=self.op_base.record.borrow_mut().values[index].to_relationship().borrow().iterator.curr_relp.clone().expect("set relp failed");
        runtime_context.set_edge(relp.start_vid,relp.eid,relp.neighbor_vid,prop_name,&value);
    }                         

    pub fn set(&mut self,runtime_context:&mut RuntimeContext){
        for set_item in &self.set_data{
            let l_variable=&set_item.variable;
            let l_prop=&set_item.property_expression;
            let sign=&set_item.sign;
            let rhs_expr=&set_item.expression;
            let labels=&set_item.node_labels;
            if l_variable.is_empty(){
                let variable_name=&l_prop.to_property().0;
                let prop_name=&l_prop.to_property().1;
                if self.op_base.record.borrow().symbol_table.symbols.contains_key(variable_name){
                    let type_=self.op_base.record.borrow().symbol_table.symbols.get(variable_name).unwrap()._type.clone();
                    if type_==SymbolNodeType::Node{
                        self.set_vertex(runtime_context,variable_name,prop_name, rhs_expr);
                    }
                    else if type_==SymbolNodeType::Relationship{
                        self.set_edge(runtime_context, variable_name,prop_name, rhs_expr);
                    }
                    else{todo!("now set only supports node or relationship")}
                }
                else{panic!("variable {} not defined",variable_name)}
            }   
            else{
                todo!("set like n=something or n+=something not implemented yet")
            }
        }
    }

    pub fn create_record(&mut self,runtime_context:&mut RuntimeContext){
        if !self.has_grandfather{
            let mut string=String::default();
            string.push_str(&format!("set {} properties,",runtime_context.seted_properties));
            self.op_base.record.borrow_mut().values.clear();
            self.op_base.record.borrow_mut().values.push(Entry::Constant(PropertyValue::String(string)));
        }
    }
}

impl Ops for OpSet{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(self.get_parent().is_some() && self.get_children().len()==1);
        self.has_grandfather=*runtime_context.updateop_has_grandpa.get("set").unwrap();
        self.get_children()[0].initialize(runtime_context);
        self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::Depleted{return OpResult::Depleted;}
        let mut child=self.get_children()[0].clone();
        if self.has_grandfather{
            if child.consume(runtime_context)==OpResult::Consuming{
                self.set(runtime_context);
                return OpResult::Consuming;
            }
            else{
                println!("depleted");
                //delete?
                return OpResult::Depleted;
            }
        }
        else{
            while(child.consume(runtime_context)==OpResult::Consuming){
                self.set(runtime_context);
            }
            //dodelete
            self.create_record(runtime_context);
            self.op_base.op_state=OpState::Depleted;
            return OpResult::Consuming;
        }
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
        return OpType::Set;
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