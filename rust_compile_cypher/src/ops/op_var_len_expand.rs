use std::{cell::RefCell, rc::Rc, any::Any, collections::HashSet};
use crate::typedef::{Node, Relationship, PatternGraph, RuntimeContext, OutEdgeIterator, EdgeKey, NodeKey, Entry, EdgeIteratorWrapper, LinkDirection};
use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpState};

//todo:入度方向迭代器实现，出入度迭代器包装、初始化迭代器时容量
#[derive(Default,Debug,Clone)]
pub struct OpVarLenExpand{
    pub op_base:OpBase,
    pub name:String,
    pub start:Rc<RefCell<Node>>,
    pub relp:Rc<RefCell<Relationship>>,
    pub neighbor:Rc<RefCell<Node>>,
    pub pattern_graph:PatternGraph,
    pub symbol_table_id:i64,
    pub min_hop:usize,
    pub max_hop:usize,
    pub curr_hop:usize,
    pub effective_hop:Vec<usize>,
    pub cursor_start:usize,
    pub hop_idx:usize,//指明effective_hop中的索引
    pub hop_len:usize,//指明effective_hop中的长度
    pub eits:Vec<EdgeIteratorWrapper>,
    pub start_record_idx:usize,//symbol table中的id
    pub neighbor_record_idx:usize,//symbol table中的id
    pub relp_record_idx:usize,//symbol table中的id
    pub flag:bool,//是否第一次consume
}

impl OpVarLenExpand{
    pub fn new(pattern_graph:&PatternGraph,start:Rc<RefCell<Node>>,neighbor:Rc<RefCell<Node>>,relp:Rc<RefCell<Relationship>>)->Self{
        let mut op_var_len_expand=OpVarLenExpand::default();
        op_var_len_expand.name="var_len_expand".to_string();
        op_var_len_expand.start=start.clone();
        op_var_len_expand.relp=relp.clone();
        op_var_len_expand.neighbor=neighbor.clone();
        op_var_len_expand.pattern_graph=pattern_graph.clone();
        op_var_len_expand.min_hop=relp.borrow().min_hop as usize;
        op_var_len_expand.max_hop=relp.borrow().max_hop as usize;
        
        op_var_len_expand.op_base.modifies.push(neighbor.borrow().name.clone());
        op_var_len_expand.op_base.modifies.push(relp.borrow().name.clone());
        
        op_var_len_expand.op_base.op_state=OpState::UnInitialized;
        // println!("start node:{:?}",start);

        // println!("var len eff hops:{:?}",relp.borrow().effective_hops);

        op_var_len_expand.effective_hop=relp.borrow().effective_hops.clone();
        op_var_len_expand.hop_idx=0;
        op_var_len_expand.hop_len=relp.borrow().effective_hops.len();

        //设置符号表中id
        assert!(pattern_graph.symbol_table.symbols.contains_key(&start.borrow().name));
        assert!(pattern_graph.symbol_table.symbols.contains_key(&neighbor.borrow().name));
        assert!(pattern_graph.symbol_table.symbols.contains_key(&relp.borrow().name));
        op_var_len_expand.symbol_table_id=pattern_graph.symbol_table.symbol_table_id;
        let symbols=&pattern_graph.symbol_table.symbols;
        op_var_len_expand.start_record_idx=symbols.get(&start.borrow().name).unwrap().id;
        op_var_len_expand.neighbor_record_idx=symbols.get(&neighbor.borrow().name).unwrap().id;
        op_var_len_expand.relp_record_idx=symbols.get(&relp.borrow().name).unwrap().id;
        op_var_len_expand.flag=true;
        op_var_len_expand.op_base.op_state=OpState::UnInitialized;
        return op_var_len_expand;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpVarLenExpand:\n"));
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

impl Ops for OpVarLenExpand{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        let mut children=self.op_base.get_children();
        assert!(!children.is_empty());
        let child=children.get_mut(0).unwrap();
        let res=child.initialize(runtime_context);
        if res!=OpResult::Consuming{
            return res;
        }
        runtime_context.visited_edges_map.insert(self.symbol_table_id,Default::default());
        self.op_base.record=child.borrow_mut().get_op_base().record.clone();

        self.op_base.record.borrow_mut().values[self.start_record_idx]=Entry::Node(self.start.clone());
        self.op_base.record.borrow_mut().values[self.neighbor_record_idx]=Entry::Node(self.neighbor.clone());
        self.op_base.record.borrow_mut().values[self.relp_record_idx]=Entry::Relationship(self.relp.clone());
        if self.effective_hop.is_empty(){
            return OpResult::Depleted
        }

        // //不使用有效跳数
        // for i in self.min_hop..self.max_hop {
        //     self.eits.push(EdgeIteratorWrapper::default());
        // }

        //使用有效跳数
        for i in 0..*self.effective_hop.last().unwrap() {
            self.eits.push(EdgeIteratorWrapper::default());
        }

        self.cursor_start=self.relp.borrow().cursor_start;
        // println!("var len cursor start:{:?}",self.cursor_start);


        // println!("child record :{:?}",child.get_op_base().record);
        // println!("self record :{:?}", self.op_base.record.borrow_mut().values[self.start_record_idx]);
        // println!("start id:{},relp id:{},neighbor id:{}",self.start.borrow_mut().vid,self.relp.borrow_mut().id,self.neighbor.borrow_mut().vid);
        // println!("var len record:{:?}",self.op_base.record);
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        let mut children=self.op_base.get_children();
        assert!(!children.is_empty());
        let child=children.get_mut(0).unwrap();
        while self.op_base.op_state==OpState::UnInitialized || self.next(runtime_context) == OpResult::Refresh {
            //刷新、初始化当前算子
            let mut res;
            //flag?
            // if self.flag{
            //     res=OpResult::Consuming;
            //     self.flag=false;
            //     let vid=self.start.borrow_mut().iterator.get_curr_node().vid;
            //     self.start.borrow_mut().iterator.goto(runtime_context, vid);
            // }else{
                res=child.consume(runtime_context);
            // }
            self.relp.borrow_mut().path.clear();
            self.op_base.op_state=OpState::Reset;
            //rintln!("state2 : {:?}",self.op_base.op_state);
            if res!=OpResult::Consuming{
                self.op_base.op_state=OpState::UnInitialized;
                return res;
            }
            //println!("state : {:?}",self.op_base.op_state);
        }
        //println!("record in var len:{:?}",self.op_base.record);
        return OpResult::Consuming;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.op_base.op_state=OpState::UnInitialized;
        self.curr_hop=0;
        if runtime_context.path_unique && self.relp.borrow().iterator.curr_relp.is_some(){
            runtime_context.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().remove(&self.relp.borrow().iterator.curr_relp.as_ref().unwrap().eid);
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
        res=space.clone()+&self.name+"(ALL):[";
        res.push_str(&self.start.borrow().name);
        res.push_str(match self.relp.borrow().direction{
            LinkDirection::RightToLeft => "<--",
            LinkDirection::LeftToRight => "-->",
            LinkDirection::NotSpecified => "---",
            LinkDirection::Never => todo!(),
        });
        res.push_str("*");
        res.push_str(&self.min_hop.to_string());
        res.push_str("..");
        res.push_str(&self.max_hop.to_string());
        res.push_str(" ");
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
        return OpType::VarLenExpand;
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

impl OpVarLenExpand{
    //获取第k跳的起始点的vid
    pub fn get_first_from_k_hop(&mut self,rt:&mut RuntimeContext,k:usize)->i64{
        let start_id=self.start.borrow_mut().iterator.get_curr_node().vid;
        self.relp.borrow_mut().path.clear();
        self.relp.borrow_mut().path.set_start(start_id);
        if k==0{
            return start_id;
        }
        //初始化第一个边迭代器
        self.initialize_edge_iter(start_id,self.cursor_start,rt);
        if !self.eits[0].is_valid(){
            return -1;
        }
        if k==1{
            self.relp.borrow_mut().path.append(&self.eits[0].get_curr_edge_key());
            //若有路径唯一的限制，将当前迭代器对应的边加入已访问边集合
            if rt.path_unique{
                rt.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().insert(self.eits[0].get_eid());
            }
            return self.eits[0].get_neighbor();
        }
        //若 k >= 2，则先初始化相应的路径
        for i in 0..k {
            let edge_key=EdgeKey{ eid: -1, src_key: NodeKey{vid:start_id}, dst_key: NodeKey{vid:start_id} };
            self.relp.borrow_mut().path.append(&edge_key);
        }
        return self.get_next_from_k_hop(rt, k, true);
    }

    //获取第k跳的下一个点的vid，get_first指明了是否从get_first中进行调用
    pub fn get_next_from_k_hop(&mut self,rt:&mut RuntimeContext,k:usize,get_first:bool)->i64{
        //若k=0,设置为-1，会重新刷新起始点vid
        if k==0{
            return -1;
        }
        //若有唯一性约束，先移除最后一条边的记录
        if(rt.path_unique){
            rt.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().remove(&self.eits[k-1].get_eid());
        }
        self.relp.borrow_mut().path.pop_back();

        //从get_first中调用，第一个迭代器已经初始化，不需要再次移动
        let mut get_first=get_first;
        if(!get_first || k!=1 || (rt.path_unique && rt.visited_edges_map.get(&self.symbol_table_id).unwrap().contains(&self.eits[k-1].get_eid()))){
            loop{
                self.eits[k-1].next(rt); 
                if !(self.eits[k-1].is_valid() && rt.path_unique && rt.visited_edges_map.get(&self.symbol_table_id).unwrap().contains(&self.eits[k-1].get_eid())){
                    break;
                }
            }
        }
        loop{
            if !self.eits[k-1].is_valid(){
                //当前迭代器不合法，获取前一跳的的下一个vid
                let id=self.get_next_from_k_hop(rt, k-1, get_first);
                if id<0{
                    return id;
                }
                let cursor_start=self.relp.borrow().cursor_start.clone();
                self.initialize_edge_iter(id, (k+self.cursor_start-1), rt);
                get_first=false;
            }
            //唯一性约束,移动到合法的边
            while (rt.path_unique && rt.visited_edges_map.get(&self.symbol_table_id).unwrap().contains(&self.eits[k-1].get_eid())){
                self.eits[k-1].next(rt);
            }
            if self.eits[k-1].is_valid(){
                break;
            }
        }
        if !self.eits[k-1].is_valid(){
            return -1;
        }
        self.relp.borrow_mut().path.append(&self.eits[k-1].get_curr_edge_key());
        //唯一性约束
        if rt.path_unique{
            rt.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().insert(self.eits[k-1].get_eid());
        }
        return self.eits[k-1].get_neighbor();
    }

    //获取下一条可变长路径
    pub fn next_without_label_filter(&mut self,rt:&mut RuntimeContext)->OpResult{
        //println!("state :{:?},start id:{:?}",self.op_base.op_state,self.start.borrow().vid);
        if self.op_base.op_state==OpState::UnInitialized{
            return OpResult::Refresh;
        }
        if !self.start.borrow_mut().iterator.is_valid(rt){
            return OpResult::Refresh;
        }
         //未初始化或刷新状态，更新起始节点后，返回reset
        // println!("reset or next one!");
        if(self.op_base.op_state==OpState::Reset){
            // //不使用有效跳数
            // self.curr_hop=self.min_hop;
            //使用有效跳数
            self.hop_idx=0;
            self.curr_hop=self.effective_hop[self.hop_idx];

            let nerghbour_id=self.get_first_from_k_hop(rt, self.curr_hop);
            if nerghbour_id<0{
                return OpResult::Refresh;
            }
            //println!("start id :{:?},neighbour id:{:?}",self.start.borrow().vid,nerghbour_id);
            self.neighbor.borrow_mut().push_vid(nerghbour_id, rt);
            self.op_base.op_state=OpState::Consuming;
            return OpResult::Consuming;
        }
        //获取第k跳的下一个邻居id
        let vid=self.get_next_from_k_hop(rt, self.curr_hop, false);
        if(vid>=0){
            self.neighbor.borrow_mut().push_vid(vid, rt);
            return OpResult::Consuming;
        }else{
            // println!("current hop1:{:?}",self.curr_hop);
            // //不使用有效跳数
            // if self.curr_hop==self.max_hop{
            //     return OpResult::Refresh;
            // }
            // self.curr_hop+=1;

            //使用有效跳数
            if self.hop_idx==self.hop_len-1{
                return OpResult::Refresh;
            }
            self.hop_idx+=1;
            self.curr_hop=self.effective_hop[self.hop_idx];
            
            let vid = self.get_first_from_k_hop(rt, self.curr_hop-1);
            if(vid<0){
                return OpResult::Refresh;
            }
            if(self.curr_hop>1 && !self.eits[self.curr_hop-2].is_valid()){
                panic!("internal error!");
            }
            self.initialize_edge_iter(vid,self.curr_hop+self.cursor_start-1, rt);
            loop{
                if(!self.eits[self.curr_hop-1].is_valid()){
                    let vid=self.get_next_from_k_hop(rt, self.curr_hop-1, false);
                    if vid<0{
                        return OpResult::Refresh;
                    }
                    self.initialize_edge_iter(vid,self.curr_hop+self.cursor_start-1, rt);
                }
                //若包含路径唯一约束，则继续迭代
                while (rt.path_unique && rt.visited_edges_map.get(&self.symbol_table_id).unwrap().contains(&self.eits[self.curr_hop-1].get_eid())){
                    self.eits[self.curr_hop-1].next(rt);
                }
                if(self.eits[self.curr_hop-1].is_valid()){
                    break;
                }
            }
            self.neighbor.borrow_mut().push_vid(self.eits[self.curr_hop-1].get_neighbor(), rt);
            self.relp.borrow_mut().path.append(&self.eits[self.curr_hop-1].get_curr_edge_key());
            //println!("path:{:?}",self.relp.borrow_mut().path);
            if rt.path_unique{
                rt.visited_edges_map.get_mut(&self.symbol_table_id).unwrap().insert(self.eits[self.curr_hop-1].get_eid());
            }
            return OpResult::Consuming;
        }
    }
    pub fn next(&mut self,rt: &mut RuntimeContext)->OpResult{
        //根据label进行过滤，todo
        loop{
            if(self.next_without_label_filter(rt)!=OpResult::Consuming){
                return OpResult::Refresh;
            }
            let flag1=self.neighbor.borrow().labels.is_empty();
            let flag2=self.neighbor.borrow_mut().is_valid_after_materialize(rt);
            let cypher_labels= self.neighbor.borrow_mut().iterator.get_curr_node().labels;
            let real_labels=self.neighbor.borrow_mut().labels.clone().into_iter().collect::<HashSet<String>>();
            let flag3=real_labels.is_superset(&cypher_labels);
            //println!("real labels:{:?},cypher labels:{:?},flag 3:{:?}",real_labels,cypher_labels,flag3);
            //迭代器指向的顶点的标签必须是neighbor的超集
            //继续迭代的条件：1.邻居标签不为空 2.物化后迭代器有效 3.查询点的标签必须是cypher中标签的超集
            if !(!flag1 && flag2 && !flag3){
                break;
            }
        }
        return OpResult::Consuming;
    }
    //根据起点的vid、边迭代器序号初始化迭代器
    pub fn initialize_edge_iter(&mut self,start_id:i64,cursor_index:usize,rt:&mut RuntimeContext){
        // let curosr=rt.edge_cursors.get(cursor_index).unwrap();
        // println!("cursor index:{:?}",cursor_index);
        let direction=&self.relp.borrow().direction;
        match direction {
            crate::typedef::LinkDirection::RightToLeft => {
                self.eits[cursor_index-self.cursor_start]=EdgeIteratorWrapper::InEdgeIterator(Default::default());
                self.eits.get_mut(cursor_index-self.cursor_start).unwrap().initialize(start_id, cursor_index, rt);
            },
            crate::typedef::LinkDirection::LeftToRight => {
                //self.eits.get_mut(cursor_index).unwrap()=EdgeIteratorWrapper::OutEdgeIterator(Default::default());
                self.eits[cursor_index-self.cursor_start]=EdgeIteratorWrapper::OutEdgeIterator(Default::default());
                // self.eits.get_mut(cursor_index).unwrap().initialize(start_id, cursor_index, rt);
                self.eits.get_mut(cursor_index-self.cursor_start).unwrap().initialize(start_id, cursor_index, rt);
            },
            crate::typedef::LinkDirection::NotSpecified => todo!(),
            crate::typedef::LinkDirection::Never => {
                panic!("wrong direction!")
            },
        }
    }
}