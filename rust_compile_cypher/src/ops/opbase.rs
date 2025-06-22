use crate::{ops::*, typedef::{RuntimeContext, Record}};
use std::{rc::Rc, cell::RefCell, fmt::Debug,marker::Sized, any::Any};

#[derive(Debug,Clone,PartialEq)]
pub enum OpType{
    Aggregate,
    AllNodeScanDynamic,
    AllNodeScan,
    Apply,
    Argument,
    CartesianProduct,
    Create,
    Delete,
    Distinct,
    ExpandAll,
    Filter,
    InqueryCall,
    Limit,
    Merge,
    NodeByIdSeek,
    NodeByLabelScanDynamic,
    NodeByLabelScan,
    NodeIndexSeekDynamic,
    NodeIndexSeek,
    Optional,
    ProduceResults,
    Project,
    RelationshipCount,
    Remove,
    Set,
    Skip,
    Sort,
    StandaloneCall,
    Topn,
    Union,
    Unwind,
    VarLenExpandInto,
    VarLenExpand,
    Never,
}
impl Default for OpType{
    fn default() -> Self {
        OpType::Never
    }
}


pub trait Ops{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult;
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult;
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult;
    
    fn dump_tree(&self,res:String,height:i64)->String;
    fn dump_node(&self,height:i64)->String;
    fn get_self(&self)->Option<Rc<RefCell<dyn Ops>>>;
    fn get_children(&self)->Vec<Rc<RefCell<dyn Ops>>>;
    fn get_parent(&self)->Option<Rc<RefCell<dyn Ops>>>;
    fn get_type(&self)->OpType;
    fn get_modifies(&self)->Vec<String>;
    fn get_op_base(&self)->OpBase;
    fn is_scan(&self)->bool;
    fn is_dynamic_scan(&self)->bool;
    fn is_stream_root(&self)->bool;
    // fn test_print(&self,height:i64)->String;
    fn add_child(&mut self,op_parent:Rc<RefCell<dyn Ops>>,op_child:Rc<RefCell<dyn Ops>>);
    fn set_parent(&mut self,op_parent:Rc<RefCell<dyn Ops>>);
    fn remove_child(&mut self,op_child:Rc<RefCell<dyn Ops>>);
    fn remove_child_by_index(&mut self,index:usize);
    fn remove_parent(&mut self);
    fn push_in_between(&mut self,op_parent:Rc<RefCell<dyn Ops>>,op_new_child:Rc<RefCell<dyn Ops>>);
    //向下转型
    fn as_any(& mut self) -> &mut dyn Any;
}

pub trait ForRRDOps{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult;
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult;
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult;
    fn reset_tree(&mut self,runtime_context:&mut RuntimeContext);
    fn dump_tree(&self,res:String,height:i64)->String;
    fn dump_node(&self,height:i64)->String;
    fn get_children(&self)->Vec<Rc<RefCell<dyn Ops>>>;
    fn get_parent(&self)->Option<Rc<RefCell<dyn Ops>>>;
    fn get_type(&self)->OpType;
    fn get_modifies(&self)->Vec<String>;
    fn get_op_base(&self)->OpBase;
    fn is_scan(&self)->bool;
    fn is_dynamic_scan(&self)->bool;
    fn is_stream_root(&self)->bool;
    fn is_empty(&self)->bool;
    // fn test_print(&self,height:i64)->String;
    fn add_child(&mut self,op_child:Rc<RefCell<dyn Ops>>);
    fn remove_child(&mut self,op_child:Rc<RefCell<dyn Ops>>);
    fn push_in_between(&mut self,op_new_child:Rc<RefCell<dyn Ops>>);
}

// unsafe impl Send for Rc<RefCell<dyn Ops>>{}
impl ForRRDOps for Rc<RefCell<dyn Ops>>{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        return self.borrow_mut().initialize(runtime_context);
    }

    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        return self.borrow_mut().consume(runtime_context);
    }

    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        return self.borrow_mut().reset(complete,runtime_context);
    }
    fn reset_tree(&mut self,runtime_context:&mut RuntimeContext){
        self.reset(false,runtime_context);
        for child in &mut self.get_children(){
            child.reset_tree(runtime_context);
        }
    }

    fn dump_tree(&self,mut res:String,height:i64)->String{
        return self.borrow_mut().dump_tree(res, height);
    }
    fn dump_node(&self,height:i64)->String{
        return self.borrow_mut().dump_node(height);
    }
    fn get_children(&self)->Vec<Rc<RefCell<dyn Ops>>> {
        return self.borrow().get_children().clone();
    }

    fn get_parent(&self)->Option<Rc<RefCell<dyn Ops>>> {
        return self.borrow().get_parent().clone();
    }

    fn get_type(&self)->OpType {
        return self.borrow().get_type();
    }
    fn get_modifies(&self)->Vec<String>{
        return self.borrow().get_modifies();
    }
    fn get_op_base(&self)->OpBase {
        return self.borrow().get_op_base();
    }
    fn is_empty(&self)->bool {
        return self.get_type()==OpType::Never;
    }
    fn add_child(&mut self,op_child:Rc<RefCell<dyn Ops>>){
        self.borrow_mut().add_child(self.clone(),op_child.clone());
        // op_child.borrow_mut().set_parent(self.clone());
    }

    fn remove_child(&mut self,op_child:Rc<RefCell<dyn Ops>>) {
        self.borrow_mut().remove_child(op_child.clone());
        op_child.borrow_mut().remove_parent();
    }
    //将op_new_child变为self唯一的孩子,self以前的孩子变为op_new_child的孩子
    fn push_in_between(&mut self,mut op_new_child:Rc<RefCell<dyn Ops>>) {
        self.borrow_mut().push_in_between(self.clone(), op_new_child.clone());
    }


    fn is_scan(&self)->bool {
        return self.borrow_mut().is_scan();
    }

    fn is_dynamic_scan(&self)->bool {
        return self.borrow_mut().is_dynamic_scan();
    }

    fn is_stream_root(&self)->bool{
        return self.borrow_mut().is_stream_root();
    }


}

#[derive(Debug,Clone,PartialEq, Eq)]
pub enum OpResult{
    Refresh,
    Consuming,
    Depleted,
    Error,
    Never
}
impl Default for OpResult{
    fn default() -> Self {
        OpResult::Never
    }
}

#[derive(Debug,Clone,PartialEq, Eq)]
pub enum OpState{
    UnInitialized,
    Consuming,
    Reset,
    Depleted,
}
impl Default for OpState{
    fn default() -> Self {
        OpState::UnInitialized
    }
}

#[derive(Default,Debug,Clone)]
pub struct OpBase{
    pub children:Vec<Rc<RefCell<dyn Ops>>>,
    pub parent:Option<Rc<RefCell<dyn Ops>>>,
    // pub name:String,
    pub modifies:Vec<String>,
    pub op_state:OpState,
    pub record:Rc<RefCell<Record>>,
    pub records_num:i64//已产生的record数量
}


impl Debug for dyn Ops{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f,"{}",self.dump_tree(String::default(), 0));
        return Ok(());
    }
}



//作为默认值,没有实际用处
impl Ops for OpBase{
    fn dump_tree(&self,mut res:String,height:i64)->String {
        let mut space="".to_string();
        for i in 0..height{
            space.push_str("  ");
        }
        return space.clone()+"empty\n";
    }

    fn dump_node(&self,height:i64)->String {
        let mut space="".to_string();
        for i in 0..height{
            space.push_str("  ");
        }
        return space.clone()+"empty\n";
    }

    fn get_children(&self)->Vec<Rc<RefCell<dyn Ops>>> {
        return self.children.clone();
    }

    fn get_parent(&self)->Option<Rc<RefCell<dyn Ops>>> {
        return self.parent.clone();
    }

    fn get_type(&self)->OpType {
        return OpType::Never;
    }
    fn get_modifies(&self)->Vec<String>{
        return self.modifies.clone();
    }
    fn get_op_base(&self)->OpBase {
        return OpBase::default();
    }
    fn is_scan(&self)->bool {
        return false;
    }

    fn is_dynamic_scan(&self)->bool {
        return false;
    }

    fn is_stream_root(&self)->bool {
        return false;
    }

    fn add_child(&mut self,op_parent:Rc<RefCell<dyn Ops>>,op_child:Rc<RefCell<dyn Ops>>) {}

    fn set_parent(&mut self,op_parent:Rc<RefCell<dyn Ops>>) {}

    fn remove_child(&mut self,op_child:Rc<RefCell<dyn Ops>>) {}

    fn remove_child_by_index(&mut self,index:usize){}

    fn remove_parent(&mut self) {}

    fn push_in_between(&mut self,op_parent:Rc<RefCell<dyn Ops>>,op_new_child:Rc<RefCell<dyn Ops>>) {}

    //向下转型
    fn as_any(&mut self) -> &mut dyn Any {
        self
    }
    

    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        return OpResult::Never;
    }
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        return OpResult::Never;
    }

    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        return OpResult::Never;
    }

    fn get_self(&self)->Option<Rc<RefCell<dyn Ops>>> {
        None
    }

}
