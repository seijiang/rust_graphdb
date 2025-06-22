use std::{cell::RefCell, rc::Rc, any::Any};
use symbol_table::SymbolTable;

use crate::{ops::ForRRDOps, typedef::{symbol_table, QueryPart, ProjectionBody, ArithExprNode, RuntimeContext, Record}};

use super::{OpBase,Ops, OpType,OpResult, OpState};

#[derive(Default,Debug,Clone)]
pub struct OpProject{
    pub op_base:OpBase,
    pub name:String,
    pub symbol_table:SymbolTable,
    pub return_elements:Vec<ArithExprNode>,
    pub return_alias:Vec<String>,
    pub single_response:bool,
}

impl OpProject{
    pub fn new(query_part:&QueryPart,symbol_table:&SymbolTable)->Self{
        let mut op_project=OpProject::default();
        op_project.name="project".to_string();
        op_project.symbol_table=symbol_table.clone();
        op_project.build_arithmetic_expr(query_part);
        return op_project;
    }

    pub fn build_arithmetic_expr(&mut self,query_part:&QueryPart){
        let mut projection_body:&ProjectionBody;
        if query_part.return_clause.is_some(){
            projection_body=&(query_part.return_clause.as_ref().unwrap().projection_body);
        }
        else{
            projection_body=&(query_part.with_clause.as_ref().unwrap().projection_body);
        }
        let return_items=&projection_body.return_items;
        for item in return_items{
            let expr=&item.expr;
            let variable=&item.as_variable;
            let mut arith_node=ArithExprNode::new(expr, &query_part.symbol_table);
            arith_node.set_alias(variable);
            self.return_elements.push(arith_node);
            if variable.is_empty(){
                self.return_alias.push(expr.to_String());
            }
            else{
                self.return_alias.push(variable.clone());
                self.op_base.modifies.push(variable.clone());
            }
        }
    
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpProject:\n"));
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

impl Ops for OpProject{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if !self.get_children().is_empty(){
            let res=self.get_children()[0].initialize(runtime_context);
            if res!=OpResult::Consuming{return res;}
        }
        self.single_response=false;
        self.op_base.record=Rc::new(RefCell::new(Record::new(self.return_elements.len(),&SymbolTable::default())));
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        //根据孩子中record和返回的算术节点，计算得到entry，并加入到本节点中record中
        let mut res=OpResult::Consuming;
        let mut record=Record::default();
        if !self.get_children().is_empty(){
            assert!(self.get_children().len()==1);
            res=self.get_children()[0].consume(runtime_context);
            record=self.get_children()[0].get_op_base().record.borrow_mut().clone();
        }
        else{
            if self.single_response{return OpResult::Depleted;}
            self.single_response=true;
        }
        if res!=OpResult::Consuming{return res;}
        // println!("return element :{:?}",self.return_elements);
        for index in 0..self.return_elements.len(){
            let mut return_element=self.return_elements[index].clone();
            let value=return_element.evaluate(runtime_context, &record);
            // println!("value : {:?}",value);
            self.op_base.record.borrow_mut().values[index]=value;
        }
        // println!("project record:{:?}",self.op_base.record);
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        if complete{
            *(self.op_base.record.borrow_mut())=Record::default();
            self.single_response=false;
            self.op_base.op_state=OpState::default();
        }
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
            res.push_str(&child.clone().borrow_mut().dump_tree(String::default(),height+1));
        }
        return res;
    }
    fn dump_node(&self,height:i64)->String{
        let mut space="".to_string();
        for i in 0..height{
            space.push_str("  ");
        }
        let mut res=String::default();
        res=space.clone()+"project:[";
        for alias in &self.return_alias {
            res+=alias;
            res+=",";
        }
        if(!self.return_alias.is_empty()){
            res.pop();
        }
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
        return OpType::Project;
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
        // println!("index:{}",index);
        // let c=self.clone().get_children()[0].clone();
        // println!("rem:{:?}",c.get_parent().clone());
        for mut child in &mut self.op_base.children{
            // println!("child:{:?}",(child).get_parent().clone());
            // println!("child:{}",(child).borrow_mut().get_parent().unwrap().borrow_mut().dump_tree(String::default(), 0));
            if Rc::ptr_eq(&child, &op_child) {break;}
            else {index+=1;}
        }
        // println!("index:{}",index);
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
    fn push_in_between(&mut self,op_parent:Rc<RefCell<dyn Ops>>,mut op_new_child:Rc<RefCell<dyn Ops>>){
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