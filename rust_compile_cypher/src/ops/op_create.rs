use std::{cell::RefCell, rc::Rc, any::Any, collections::{HashMap, HashSet}, mem::swap};
use crate::typedef::{QueryPart, PatternGraph, SymbolTable, Derivation, CreateClause, RuntimeContext, runtime_context, NodePattern, Record, Property, PropertyType, NodeValue, Type, PrimaryKey, NodeKey, Node, Entry, PropertyValue, RelationshipPattern, LinkDirection, FinalNode, FinalRelationship};

use super::{OpBase,Ops, OpType,OpResult, ForRRDOps, OpState};

#[derive(Default,Debug,Clone)]
pub struct OpCreate{
    pub op_base:OpBase,
    pub name:String,
    pub symbol_table:SymbolTable,
    pub pattern_graph:PatternGraph,
    pub create_data:Vec<CreateClause>,
    pub has_son:bool,
    pub has_grandfather:bool,
}

impl OpCreate{
    pub fn new(query_part:&QueryPart,pattern_graph:&PatternGraph)->Self{
        let mut op_create=OpCreate::default();
        op_create.name="create".to_string();
        op_create.symbol_table=pattern_graph.symbol_table.clone();
        op_create.pattern_graph=pattern_graph.clone();
        for node in &pattern_graph.nodes{
            if node.borrow().derivation==Derivation::CREATED{op_create.op_base.modifies.push(node.borrow().name.clone());}
            for relp_id in &node.borrow().rhs_rels{
                let relp=pattern_graph.get_relp(*relp_id).unwrap();
                if relp.borrow().derivation==Derivation::CREATED{op_create.op_base.modifies.push(relp.borrow().name.clone());}
            }
        }
        op_create.create_data=query_part.create_clauses.clone();
        return op_create;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpCreate:\n"));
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

    pub fn create_vertex(&self,runtime_context:&mut RuntimeContext,node_pattern:&NodePattern){
        //遍历parse tree获取的variable,labels,properties
        let variable=&node_pattern.variable;
        let labels=&node_pattern.labels;
        let pattern_properties=&node_pattern.properties;
        //转换为自定义的properties
        let properties=&PatternGraph::fetch_properties(pattern_properties);
        // a.iter().filter(|&u| b.contains(u)).collect::<Vec<_>>()
        let vid=runtime_context.add_vertex(labels, properties);
        if vid!=-1{
            runtime_context.created_vertex+=1;
        }
        else{
            panic!("create vertex failed");
        }
        //更改node的值
        if !variable.is_empty(){
            let mut node=self.pattern_graph.get_node_by_name(&variable);
            if node.is_none(){todo!("not implemented yet");}
            node.as_mut().unwrap().borrow_mut().visited=true;
            let curr_node=FinalNode{ vid:vid, labels: HashSet::from_iter(labels.clone()), properties: properties.clone() };
            node.as_mut().unwrap().borrow_mut().iterator.set_curr_node(&curr_node);
            if self.has_grandfather{
                assert!(self.symbol_table.symbols.contains_key(variable));
                let symbol_node=self.symbol_table.symbols.get(variable).unwrap();
                self.op_base.record.borrow_mut().values[symbol_node.id]=Entry::Node(node.unwrap().clone());
            }
        }
    }


    pub fn create_edge(&self,runtime_context:&mut RuntimeContext,src_node_pattern:&NodePattern,relp_pattern:&RelationshipPattern,dst_node_pattern:&NodePattern){
        let mut src_node_name=&src_node_pattern.variable;
        let mut dst_node_name=&dst_node_pattern.variable;
        let link_direction=&relp_pattern.direction;
        let rd=&relp_pattern.rd;
        if *link_direction==LinkDirection::RightToLeft{
            swap(&mut src_node_name, &mut dst_node_name);
        }
        else if *link_direction!=LinkDirection::LeftToRight{
            panic!("create edge must specify direction");
        }
        let edge_name=&rd.variable;
        let labels=&rd.labels;
        let pattern_properties=&rd.properties;
        let properties=PatternGraph::fetch_properties(pattern_properties);
        let range_literal=&rd.range_literal;
        if !(range_literal.0==-1&&range_literal.1==-1)&&!(range_literal.0==1&&range_literal.1==1){
            panic!("create edge cannot use range literal more than 1");
        }
        let src_node=self.pattern_graph.get_node_by_name(src_node_name).expect("create failed");
        let dst_node=self.pattern_graph.get_node_by_name(dst_node_name).expect("create failed");
        let src_vid=src_node.borrow().iterator.get_curr_node().vid;
        let dst_vid=dst_node.borrow().iterator.get_curr_node().vid;
        let src_labels=&src_node.borrow().iterator.get_curr_node().labels.into_iter().collect::<Vec<String>>();
        let dst_labels=&dst_node.borrow().iterator.get_curr_node().labels.into_iter().collect::<Vec<String>>();
        if src_vid<0 || dst_vid<0{
            panic!("invalid vertex for create edge");
        }
        let eid=runtime_context.add_edge(src_vid, dst_vid, src_labels,dst_labels,labels, &properties);
        if eid==-1{
            panic!("create edge failed");
        }
        runtime_context.created_edge+=1;
        //更改relp的值
        if !edge_name.is_empty(){
            let mut relp=self.pattern_graph.get_relp_by_name(edge_name);
            if relp.is_none(){todo!("not implemented yet");}
            relp.as_mut().unwrap().borrow_mut().iterator.curr_relp=Some(FinalRelationship{ 
                eid:eid, start_vid: src_vid, neighbor_vid: dst_vid, labels: HashSet::from_iter(labels.clone()), properties: properties.clone()
            });
            if self.has_grandfather{
                assert!(self.symbol_table.symbols.contains_key(edge_name));
                let symbol_node=self.symbol_table.symbols.get(edge_name).unwrap();
                self.op_base.record.borrow_mut().values[symbol_node.id]=Entry::Relationship(relp.unwrap().clone());
            }
        }
    }
    pub fn create(&mut self,runtime_context:&mut RuntimeContext){
        for clause in &self.create_data{
            for pattern_part in &clause.pattern{
                let mut lhs_pattern=&pattern_part.node_pattern;
                let mut pattern_ele_chains=&pattern_part.pattern_element_chains;
                if pattern_ele_chains.is_empty(){
                    self.create_vertex(runtime_context,lhs_pattern);
                }
                else{
                    for ele_chain in pattern_ele_chains{
                        let rhs_pattern=&ele_chain.node_pattern;
                        let relp_pattern=&ele_chain.rp;
                        let lhs_node=self.pattern_graph.get_node_by_name(&lhs_pattern.variable).unwrap();
                        let rhs_node=self.pattern_graph.get_node_by_name(&rhs_pattern.variable).unwrap();
                        if lhs_node.borrow().derivation==Derivation::CREATED && !lhs_node.borrow().visited{
                            self.create_vertex(runtime_context, lhs_pattern);
                        }
                        if rhs_node.borrow().derivation==Derivation::CREATED && !rhs_node.borrow().visited{
                            self.create_vertex(runtime_context, rhs_pattern);
                        }
                        self.create_edge(runtime_context, lhs_pattern, relp_pattern, rhs_pattern);
                        lhs_pattern=rhs_pattern;
                    }
                }
            }
        }
    }

    //如果没有爷爷,需要自己创建record
    pub fn create_record(&mut self,runtime_context:&mut RuntimeContext){
        if !self.has_grandfather{
            let mut string=String::default();
            string.push_str(&format!("created {} vertices,",runtime_context.created_vertex));
            string.push_str(&format!("created {} edges",runtime_context.created_edge));
            self.op_base.record.borrow_mut().values.clear();
            self.op_base.record.borrow_mut().values.push(Entry::Constant(PropertyValue::String(string)));
        }
    }
}

impl Ops for OpCreate{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        assert!(self.get_parent().is_some() && self.get_children().len()<2);
        self.has_son=!(self.get_children().is_empty());
        // self.has_grandfather=self.has_grandfather();
        self.has_grandfather=*runtime_context.updateop_has_grandpa.get("create").unwrap();
        for child in &mut self.get_children(){
            child.initialize(runtime_context);
        }
        if !self.has_son{
            self.op_base.record=Rc::new(RefCell::new(Record::new(self.symbol_table.symbols.len(), &self.symbol_table)))
        }
        else{
            self.op_base.record=self.get_children()[0].get_op_base().record.clone();
        }
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if self.op_base.op_state==OpState::Depleted{return OpResult::Depleted;}
        if !self.has_son{
            self.create(runtime_context);
            self.create_record(runtime_context);
            self.op_base.op_state=OpState::Depleted;
            return OpResult::Consuming;
        }
        else{
            let mut child=self.get_children()[0].clone();
            if !self.has_grandfather{
                while(child.consume(runtime_context)==OpResult::Consuming){
                    self.create(runtime_context);
                }
                self.create_record(runtime_context);
                self.op_base.op_state=OpState::Depleted;
                return OpResult::Consuming;
            }
            else{
                if child.consume(runtime_context)==OpResult::Consuming{
                    self.create(runtime_context);
                    return OpResult::Consuming;
                }
                else{
                    return OpResult::Depleted;
                }
            }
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
        return OpType::Create;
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