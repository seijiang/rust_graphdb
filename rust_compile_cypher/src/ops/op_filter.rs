use std::{cell::RefCell, rc::Rc, any::Any};
use super::{OpBase,Ops, OpType,OpResult,ForRRDOps};
use crate::typedef::{Filter, RuntimeContext, FilterType, InFilter};
#[derive(Default,Debug,Clone)]
pub struct OpFilter{
    pub op_base:OpBase,
    pub filter:Rc<RefCell<Filter>>,
    pub name:String,
}

impl OpFilter{
    pub fn new(filter:Rc<RefCell<Filter>>)->Self{
        let mut op_filter=OpFilter::default();
        op_filter.name="filter".to_string();
        op_filter.filter=filter.clone();
        return op_filter;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpFilter:\n"));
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
    pub fn initialize_filter(op:Rc<RefCell<dyn Ops>>,mut filter_root:&mut Filter){
        println!("initial filter");
        if let Filter::InFilter(filter)=filter_root{
            Self::locate_and_set_producer(op.clone(),filter);
        }
        match filter_root{
            Filter::Binary(left, right, _) => {
                Self::initialize_filter(op.clone(),left);
                Self::initialize_filter(op.clone(),right);
            },
            Filter::Unary(filter, _) => Self::initialize_filter(op.clone(),filter),
            _ => {},
        }
    }
    pub fn locate_and_set_producer(op:Rc<RefCell<dyn Ops>>,in_filter:&mut InFilter)->bool{
        let mut all_modified=true;
        //println!("locate");
        for child in &op.get_children(){
            //println!("locate");
            all_modified=true;
            if child.get_type()==OpType::Argument{
                for alias in in_filter.arith_expr_right.extract_alias(){
                    if !child.get_op_base().modifies.contains(&alias){
                        all_modified=false;
                    }
                }
                if all_modified{
                    in_filter.producer_op=Some(child.clone());
                    return true;
                }
                else{
                    if Self::locate_and_set_producer(child.clone(), in_filter){
                        return true;
                    }
                }
            }
            else{
                if Self::locate_and_set_producer(child.clone(), in_filter){
                    return true;
                }
            }
        }
        return false;
    }
}

impl Ops for OpFilter{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(!self.get_children().is_empty());
        let res=self.get_children()[0].initialize(runtime_context);
        if res!=OpResult::Consuming{return res;}
        self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        // Self::initialize_filter(self.get_self().clone().unwrap(),&mut self.filter.clone().borrow_mut());
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        while(true){
            let mut child=self.get_children()[0].clone();
            let res=child.consume(runtime_context);
            if res!=OpResult::Consuming{return res;}
            if self.filter.borrow_mut().do_filter(runtime_context, &child.get_op_base().record.clone().borrow()){
                break;
            }
        }
        return OpResult::Consuming;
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
        match self.filter.borrow().get_type(){
            FilterType::EMPTY => res.push_str("empty"),
            FilterType::UNARY => res.push_str("unary"),
            FilterType::BINARY => res.push_str("binary"),
            FilterType::RANGE_FILTER => res.push_str("range filter"),
            FilterType::TEST_NULL_FILTER => res.push_str("test null filter"),
            FilterType::TEST_IN_FILTER => res.push_str("test in filter"),
            FilterType::TEST_EXISTS_FILTER => res.push_str("test exists filter"),
            FilterType::LABEL_FILTER => res.push_str("label filter"),
            FilterType::STRING_FILTER => res.push_str("string filter"),
            FilterType::Never => res.push_str("empty"),
        }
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
        return OpType::Filter;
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