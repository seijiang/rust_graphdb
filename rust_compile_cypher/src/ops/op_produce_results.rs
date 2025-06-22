use std::collections::HashSet;
use std::io::Write;
use std::fs::{File, self};
use std::{ptr,cell::RefCell, rc::Rc, any::Any,fs::OpenOptions};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::typedef::{RuntimeContext, Record, symbol_table, Entry, FinalEntry, FinalRecord, runtime_context};
use super::{ForRRDOps, OpResult, OpState};

use super::{OpBase,Ops, OpType};

unsafe impl Send for OpProduceResults{}
#[derive(Default,Debug,Clone)]
pub struct OpProduceResults{
    pub op_base:OpBase,
    pub name:String,
    pub records:Vec<FinalRecord>,
}

impl PartialEq for OpProduceResults{
    fn eq(&self, other: &Self) -> bool {
        return ptr::eq(self, other);
    }
}
impl Eq for OpProduceResults{}
impl OpProduceResults{
    pub fn new()->Self{
        let mut op_produce_results=OpProduceResults::default();
        op_produce_results.name="produce_results".to_string();
        return op_produce_results;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpProduceResults:\n"));
    //     res.push_str(&(space.clone()+"  name:"+&self.name+"\n"));
    //     res.push_str(&(space.clone()+"  children:\n"));
    //     for child in self.op_base.children.clone(){
    //         res.push_str(&child.test_print(height));
    //     }
    //     res.push_str(&(space.clone()+"  parent:\n"));
    //     match self.op_base.parent.clone(){
    //         Some(s) => {
    //             res.push_str(&s.test_print(height));
    //         },
    //         None => {res.push_str(&(space.clone()+"    empty\n"));},
    //     }
    //     return res;
    // }
    pub fn add_record_num(&mut self){
        self.op_base.records_num+=1;
        for child in self.get_children(){
            Self::add_record_num_dfs(child.clone());
        }
    }
    pub fn add_record_num_dfs(root:Rc<RefCell<dyn Ops>>){
        root.get_op_base().records_num+=1;
        for child in root.get_children(){
            Self::add_record_num_dfs(child.clone());
        }
    }

    pub fn write_head(runtime_context:&mut RuntimeContext,file:&mut File){
        // println!("record:{:?}",self.records.len());
        let mut header=String::default();
        for column in &runtime_context.result_info.header.columns{
            if column.alias.is_empty(){
                header.push_str(&format!("{}|",column.name));
            }
            else{
                header.push_str(&format!("{}|",column.alias));
            }
        }
        if !header.is_empty(){header.pop();}
        file.write_all(format!("{}\n",header).as_bytes()).expect("write failed");
    }
}

impl Ops for OpProduceResults{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if !self.get_children().is_empty(){
            //可能出现single_create或single_delete等情况,即create等节点无祖父
            //如果有多个single_query,则至少有ProduceResults->Union
            //如果有多个part,则至少有ProduceResults->Project->Apply
            //所以只能是单个part且无return clause,即只有update clause,由于多个相同类型的update clause并为一个op节点
            //所以只会有一个single_xx且不会有两个相同类型的op节点一个为single另一个不是
            match self.get_children()[0].get_type(){
                OpType::Create=>{runtime_context.updateop_has_grandpa.insert("create".to_string(), false);}
                OpType::Delete=>{runtime_context.updateop_has_grandpa.insert("delete".to_string(), false);}
                OpType::Merge=>{runtime_context.updateop_has_grandpa.insert("merge".to_string(), false);}
                OpType::Set=>{runtime_context.updateop_has_grandpa.insert("set".to_string(), false);}
                OpType::Remove=>{runtime_context.updateop_has_grandpa.insert("remove".to_string(), false);}
                _=>{}
            }
            File::create("output/record.txt").expect("create failed");
            let mut file = OpenOptions::new().write(true).truncate(true).open("output/record.txt").expect("create failed");
            Self::write_head(runtime_context,&mut file);
            let res=self.get_children()[0].initialize(runtime_context);
            if res!=OpResult::Consuming{
                runtime_context.execution_complete_time=SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                return res;
            };
        }
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.get_children().is_empty(){
            runtime_context.execution_complete_time=SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            return OpResult::Depleted;
        }
        // let symbol_table_ids=runtime_context.visited_edges_map.clone().into_keys();
        // for id in symbol_table_ids{
        //     runtime_context.visited_edges_map.insert(id, Default::default());
        // }
        let op_result=self.get_children()[0].consume(runtime_context);
        if op_result!=OpResult::Consuming{
            runtime_context.execution_complete_time=SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            File::create("output/record.txt").expect("create failed");
            let mut file = OpenOptions::new().write(true).truncate(true).open("output/record.txt").expect("create failed");
            // println!("record:{:?}",self.records.len());
            Self::write_head(runtime_context,&mut file);
            //去重
            if self.get_children()[0].get_type()==OpType::Union && !runtime_context.is_union_all{
                let mut distinct_records = Vec::new();
                self.records.retain(|item| match distinct_records.contains(item) {
                    true => false,
                    _ => {
                        distinct_records.push(item.clone());
                        true
                    }
                })
            }
            for record in &self.records{
                file.write_all(format!("{}\n",record.print_to_string()).as_bytes()).expect("write failed");
            }
            return op_result;
        }
        let record=FinalRecord::new(&self.get_children()[0].get_op_base().record.borrow_mut(),runtime_context);
        self.records.push(record);
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        if complete{self.op_base.op_state=OpState::UnInitialized;}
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
        return space.clone()+&self.name+"\n";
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
        return OpType::ProduceResults;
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