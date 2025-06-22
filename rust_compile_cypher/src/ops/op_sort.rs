use std::{cell::RefCell, rc::Rc, any::Any,fmt::Debug, collections::BinaryHeap};
use crate::{typedef::{SortItem, RuntimeContext, Record, ExprTypeName, symbol_table::{self, SymbolTable}, SortItemIndex, FinalRecord}, ops::OpState};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpSort{
    pub op_base:OpBase,
    pub name:String,
    pub symbol_table:SymbolTable,
    pub sort_items:Vec<SortItemIndex>,
    pub limit:i64,
    pub vec_record:Vec<FinalRecord>,
}


impl OpSort{
    //skip10 limit5,则取排序之后的11-15名
    pub fn new(sort_items:&Vec<SortItemIndex>,mut skip:i64,limit:i64,symbol_table:&SymbolTable)->Self{
        let mut op_sort=OpSort::default();
        op_sort.name="sort".to_string();
        op_sort.sort_items=sort_items.clone();
        op_sort.symbol_table=symbol_table.clone();
        if skip<0{skip=0;}
        if limit<0{op_sort.limit=0}
        else{op_sort.limit=limit+skip;}
        return op_sort;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpSort:\n"));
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
    //比较两个Record是否满足sort_items中的顺序关系
    pub fn compare(&self,l_record:&FinalRecord,r_record:&FinalRecord)->bool{
        let mut index=0;
        let mut asc=true;
        //sort_items按照优先级从大到小排列,找到第一个不相同的,根据升降序返回相应结果
        for item in &self.sort_items{
            asc=item.is_asc;
            index=item.index;
            if !(l_record.values[index].is_constant())||!(r_record.values[index].is_constant()){panic!("sort item cannot be node or relationship")}
            if l_record.values[index]!=r_record.values[index]{break;}
        }
        if asc{
            return l_record.values[index].to_constant()<=r_record.values[index].to_constant();
        }
        else{
            return l_record.values[index].to_constant()>=r_record.values[index].to_constant();
        }
    }

    //速度过慢,需要改进
    fn quick_sort(&mut self, left: usize, right: usize) {
        if left >= right {
            return;
        }
    
        let mut l = left;
        let mut r = right;
        while l < r {
            while l < r && self.compare(&self.vec_record[r] , &self.vec_record[left]) {
                r -= 1;
            }
            while l < r && !self.compare(&self.vec_record[l] , &self.vec_record[left]) {
                l += 1;;
            }
            //println!("sort before1:{},{}",self.vec_record[l].print_to_string(),self.vec_record[r].print_to_string());
            if(l!=r){
                self.vec_record.swap(l, r);
            }
            //println!("sort after1:{},{}",self.vec_record[l].print_to_string(),self.vec_record[r].print_to_string());
        }
        if(left!=l){
            //println!("sort before2:{},{}",self.vec_record[l].print_to_string(),self.vec_record[r].print_to_string());
            self.vec_record.swap(left, l);
            //println!("sort after2:{},{}",self.vec_record[l].print_to_string(),self.vec_record[r].print_to_string());
        }
        if l > 1 {
            self.quick_sort( left, l - 1);
        }
    
        self.quick_sort(r + 1, right);
    }
}

//对于有limit限制的应该用优先队列存储,这样不用存储所有结果再排序,节省空间和时间
impl Ops for OpSort{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(!self.get_children().is_empty());
        let res=self.get_children()[0].initialize(runtime_context);
        if res!=OpResult::Consuming{return res;}
        // self.priority_queue=Some(BinaryHeap::new());
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::UnInitialized{
            let mut child=self.get_children()[0].clone();
            while(child.consume(runtime_context)==OpResult::Consuming){
                //println!("sort child record:{}",child.get_op_base().record.borrow().print_to_string());
                self.vec_record.push(FinalRecord::new(&child.get_op_base().record.borrow().clone(),runtime_context));
            }
            // println!("sort:{:?}",self.vec_record);
            let right=self.vec_record.len()-1;
            // println!("sort");
            self.quick_sort(0, right);
            // println!("sort2");
            self.op_base.op_state=OpState::Consuming;
            // println!("sort vec record:{:?}",self.vec_record);
        }
        if self.vec_record.is_empty(){return OpResult::Depleted;}
        let final_record=self.vec_record.pop().unwrap();
        // println!("sort record:{}",final_record.print_to_string());
        self.op_base.record=Rc::new(RefCell::new(Record::for_sort_record(&final_record)));
            // println!("sort record:{}",self.op_base.record.borrow().print_to_string());
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.op_base.op_state=OpState::UnInitialized;
        self.vec_record.clear();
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
        for sort_item in &self.sort_items{
            res.push_str("(");
            res.push_str(&sort_item.index.to_string());
            res.push_str(",");
            res.push_str(&sort_item.is_asc.to_string());
            res.push_str(")");
            res.push_str(",");
        }
        if !self.sort_items.is_empty(){res.pop();}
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
        return OpType::Sort;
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