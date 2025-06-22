use std::{cell::RefCell, rc::Rc, any::Any, mem::swap};
use crate::typedef::{PatternGraph, Node, Relationship, Filter, RuntimeContext, LinkDirection, Entry, runtime_context, SymbolNodeType, SymbolNodeScope};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpState};

#[derive(Default,Debug,Clone)]
pub struct OpExpandAll{
    pub op_base:OpBase,
    pub name:String,
    pub start:Rc<RefCell<Node>>,
    pub relp:Rc<RefCell<Relationship>>,
    pub neighbor:Rc<RefCell<Node>>,
    pub pattern_graph:PatternGraph,
    pub symbol_table_id:i64,
    pub edge_filter:Rc<RefCell<Filter>>,
    pub start_record_idx:usize,//symbol table中的id
    pub neighbor_record_idx:usize,//symbol table中的id
    pub relp_record_idx:usize,//symbol table中的id
    pub direction:LinkDirection,
    pub expand_all:bool//表示neighbor是否为argument类型已被确定
}

impl OpExpandAll{
    pub fn new(pattern_graph:&PatternGraph,start:Rc<RefCell<Node>>,neighbor:Rc<RefCell<Node>>,relp:Rc<RefCell<Relationship>>,direction:&LinkDirection)->Self{
        let mut op_expand_all=OpExpandAll::default();
        op_expand_all.name="expand_all".to_string();
        
        op_expand_all.start=start.clone();
        op_expand_all.neighbor=neighbor.clone();
        op_expand_all.relp=relp.clone();
        op_expand_all.pattern_graph=pattern_graph.clone();
        op_expand_all.edge_filter=Default::default();
        op_expand_all.op_base.modifies.push(neighbor.borrow().name.clone());
        op_expand_all.op_base.modifies.push(relp.borrow().name.clone());
        
        assert!(pattern_graph.symbol_table.symbols.contains_key(&start.borrow().name));
        assert!(pattern_graph.symbol_table.symbols.contains_key(&neighbor.borrow().name));
        assert!(pattern_graph.symbol_table.symbols.contains_key(&relp.borrow().name));
        op_expand_all.symbol_table_id=pattern_graph.symbol_table.symbol_table_id;
        let symbols=&pattern_graph.symbol_table.symbols;
        op_expand_all.start_record_idx=symbols.get(&start.borrow().name).unwrap().id;
        op_expand_all.neighbor_record_idx=symbols.get(&neighbor.borrow().name).unwrap().id;
        op_expand_all.expand_all=symbols.get(&neighbor.borrow().name).unwrap().scope!=SymbolNodeScope::Argument;
        op_expand_all.relp_record_idx=symbols.get(&relp.borrow().name).unwrap().id;
        op_expand_all.direction=relp.borrow().direction.clone();
        if relp.borrow().direction==LinkDirection::NotSpecified{op_expand_all.direction=LinkDirection::NotSpecified;}
        else{
            if relp.borrow().direction!=*direction{
                relp.borrow_mut().direction=direction.clone();
                let new_rhs=relp.borrow().lhs;
                let new_lhs=relp.borrow().rhs;
                relp.borrow_mut().lhs=new_lhs;
                relp.borrow_mut().rhs=new_rhs;
            }
            op_expand_all.direction=direction.clone();
        }
        // else if relp.borrow().lhs==start.borrow().id{op_expand_all.direction=LinkDirection::LeftToRight;}
        // else{op_expand_all.direction=LinkDirection::RightToLeft;}
        // relp.borrow_mut().direction=op_expand_all.direction.clone();
        return op_expand_all;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpExpandAll:\n"));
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


    // pub fn initialize_edge_iterator(&mut self,runtime_context:&RuntimeContext){
    //     self.relp.borrow_mut().iterator=EdgeIterator::new(runtime_context, &self.direction, self.start.clone(), self.neighbor.clone(), self.relp.clone());
    // }
    pub fn check_to_skip_edge_filter(&mut self,runtime_context:&mut RuntimeContext)->bool{
        if !(self.edge_filter.borrow().is_empty()){
            return !self.edge_filter.borrow_mut().do_filter(runtime_context, &self.get_children()[0].get_op_base().record.borrow());
        }
        return false;
    }

    pub fn check_skip_edge(&mut self,runtime_context:&mut RuntimeContext)->bool{
        // println!("expand all1:{},{}",self.relp.borrow().get_dst_id(&self.direction,runtime_context),self.neighbor.borrow().iterator.get_curr_node().vid);
        if self.relp.borrow().iterator.valid{
            // println!("expand all:{},{}",self.relp.borrow().get_dst_id(&self.direction,runtime_context),self.neighbor.borrow().iterator.get_curr_node().vid);
            return (runtime_context.path_unique && runtime_context.visited_edges_map.get(&self.symbol_table_id).unwrap().contains(&self.relp.borrow().get_eid()))
                || self.check_to_skip_edge_filter(runtime_context)
                || (!self.expand_all&&self.relp.borrow().get_dst_id(runtime_context)!=self.neighbor.borrow().iterator.get_curr_node().vid);
        }
        return false;
    }
    pub fn next(&mut self,runtime_context:&mut RuntimeContext)->OpResult{
        if self.op_base.op_state==OpState::Reset{
            if !self.start.borrow_mut().iterator.is_valid(runtime_context){return OpResult::Refresh;}
            self.relp.borrow_mut().initialize_iterator(runtime_context,self.start.clone(),self.neighbor.clone());
            while self.check_skip_edge(runtime_context) {
                self.relp.borrow_mut().next(runtime_context,self.start.clone(),self.neighbor.clone(),&self.direction);
            }
            if !self.relp.borrow_mut().is_valid(runtime_context){return OpResult::Refresh;}
            let vid=self.relp.borrow().get_dst_id(runtime_context);
            self.neighbor.borrow_mut().push_vid(vid, runtime_context);
            if runtime_context.path_unique{
                runtime_context.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().insert(self.relp.borrow().get_eid());
            }
            self.op_base.op_state=OpState::Consuming;
            return OpResult::Consuming;
        }
        //移除之前存放在edges map的结果
        if runtime_context.path_unique{
            runtime_context.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().remove(&self.relp.borrow().get_eid());
        }
        self.relp.borrow_mut().next(runtime_context,self.start.clone(),self.neighbor.clone(),&self.direction);
        while(self.check_skip_edge(runtime_context)){
            self.relp.borrow_mut().next(runtime_context,self.start.clone(),self.neighbor.clone(),&self.direction);
        }
        if !self.relp.borrow().is_valid(runtime_context){return OpResult::Refresh;}
        // println!("not reset not fresh");
        // println!("relp:{:?}",self.relp.borrow().get_relp(runtime_context));
        let vid=self.relp.borrow().get_dst_id(runtime_context);
        self.neighbor.borrow_mut().push_vid(vid, runtime_context);
        if runtime_context.path_unique{
            runtime_context.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().insert(self.relp.borrow().get_eid());
        }
        return OpResult::Consuming;
    }
}

impl Ops for OpExpandAll{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(!self.get_children().is_empty());
        let res=self.get_children()[0].initialize(runtime_context);
        if res!=OpResult::Consuming{return res;}
        runtime_context.visited_edges_map.insert(self.symbol_table_id,Default::default());
        self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        self.op_base.record.borrow_mut().values[self.start_record_idx]=Entry::Node(self.start.clone());
        self.op_base.record.borrow_mut().values[self.neighbor_record_idx]=Entry::Node(self.neighbor.clone());
        self.op_base.record.borrow_mut().values[self.relp_record_idx]=Entry::Relationship(self.relp.clone());
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        // println!("expand_all");
        loop {
            if self.op_base.op_state!=OpState::UnInitialized{
                if self.next(runtime_context)!=OpResult::Refresh{break;}
            }
            let res=self.get_children()[0].consume(runtime_context);
            // println!("expand:{:?}",res);
            self.op_base.op_state=OpState::Reset;
            if res!=OpResult::Consuming{
                self.op_base.op_state=OpState::UnInitialized;
                return res;
            }
        }
        // while(self.op_base.op_state==OpState::UnInitialized||self.next(runtime_context)==OpResult::Refresh){
        //     let res=self.get_children()[0].consume(runtime_context);
        //     self.op_base.op_state=OpState::Reset;
        //     if res!=OpResult::Consuming{
        //         self.op_base.op_state=OpState::UnInitialized;
        //         return res;
        //     }
        // }
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.neighbor.borrow_mut().iterator.initialize(runtime_context);
        self.op_base.op_state=OpState::UnInitialized;
        if runtime_context.path_unique{
            runtime_context.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().remove(&self.relp.borrow().get_eid());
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
        let mut expand_all;
        if self.expand_all{expand_all="ALL";}
        else{expand_all="INTO";}
        res=space.clone()+&self.name+"("+expand_all+"):[";
        res.push_str(&self.start.borrow().name);
        res.push_str(match self.direction{
            LinkDirection::RightToLeft => "<--",
            LinkDirection::LeftToRight => "-->",
            LinkDirection::NotSpecified => "---",
            LinkDirection::Never => todo!(),
        });
        res.push_str(&self.neighbor.borrow().name);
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
        return OpType::ExpandAll;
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