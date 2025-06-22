use std::cell::RefCell;
use std::rc::Rc;
use std::collections::HashSet;

use crate::typedef::pattern_graph::*;
use crate::typedef::symbol_table::*;
use eq_float::{F32,F64};

use super::NodeKey;
use super::runtime_context;
use super::runtime_context::ParamTab;
use super::runtime_context::RuntimeContext;

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum RecordEntryType {
    Never,
    Constant,
    Node,
    Relationship,
    VarLenRelp,
    // Header,  // todo: useless?
    // NodeSnapshot,
    // RelpSnapshot,
}
impl Default for RecordEntryType{
    fn default() -> Self {
        RecordEntryType::Never
    }
}



#[derive(Debug,Clone,PartialEq)]
pub enum Entry {
    Constant(PropertyValue),
    Node(Rc<RefCell<Node>>),
    Relationship(Rc<RefCell<Relationship>>),
    Never,
}

impl Default for Entry{
    fn default() -> Self {
        Entry::Never
    }
}

impl Entry{
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        match self{
            Entry::Constant(c) => {
                res.push_str(&c.print_to_string());
            },
            Entry::Node(n) => {
                res.push_str(&(format!("{:?}",n.borrow_mut())));
            },
            Entry::Relationship(r) => {
                res.push_str(&format!("{:?}",r));
            },
            Entry::Never => {res.push_str("empty")},
        }
        return res;
    }
    pub fn get_type(&self)->RecordEntryType{
        match self{
            Entry::Constant(_) => return RecordEntryType::Constant,
            Entry::Node(_) => return RecordEntryType::Node,
            Entry::Relationship(r) => {
                if r.borrow().min_hop>0 && r.borrow().max_hop>=r.borrow().min_hop{
                    return RecordEntryType::VarLenRelp;
                }
                else{return RecordEntryType::Relationship;}
            },
            _=>return RecordEntryType::Never
        }
    }
    pub fn entry_to_double(&self)->F64{
        if !self.is_constant(){panic!("invalid argument for aggregate");}
        if self.to_constant().is_integer(){
            return F64(self.to_constant().to_integer() as f64);
        }
        else if self.to_constant().is_real(){
            return self.to_constant().to_real();
        }
        panic!("invalid argument for aggregate")
    }
    pub fn to_constant(&self)->&PropertyValue{
        if let Entry::Constant(c)=self{
            return c;
        }
        else{panic!("not constant");}
    }

    pub fn to_node(&self)->Rc<RefCell<Node>>{
        if let Entry::Node(n)=self{
            return n.clone();
        }
        else {panic!("not node");}
    }

    pub fn to_relationship(&self)->Rc<RefCell<Relationship>>{
        if let Entry::Relationship(r)=self{
            return r.clone();
        }
        else {panic!("not relationship");}
    }
    // pub fn to_mut_node(&mut self)->&mut Node{
    //     if let Entry::Node(n)=self{
    //         return n;
    //     }
    //     else {panic!("not node");}
    // }
    // pub fn equal_null(&self)->bool{
    //     return false;
    // }

    pub fn is_constant_but_not_list(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return !self.to_constant().is_list();
        }
        return false;
    }
    pub fn is_list(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return self.to_constant().is_list();
        }
        return false;
    }
    pub fn is_null(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return self.to_constant().is_nul();
        }
        return false;
    }

    pub fn is_bool(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return self.to_constant().is_bool();
        }
        return false;
    }

    pub fn is_integer(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return self.to_constant().is_integer();
        }
        return false;
    }

    pub fn is_real(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return self.to_constant().is_real();
        }
        return false;
    }

    pub fn is_String(&self)->bool{
        if self.get_type()==RecordEntryType::Constant{
            return self.to_constant().is_string();
        }
        return false;
    }   

    pub fn is_constant(&self)->bool{
        return self.get_type()==RecordEntryType::Constant;
    }
    pub fn is_node(&self)->bool{
        return self.get_type()==RecordEntryType::Node;
    }

    pub fn is_relationship(&self)->bool{
        return self.get_type()==RecordEntryType::Relationship;
    }

    pub fn get_entity_field(&self,property_name:String)->PropertyValue{
        match self {
            Entry::Constant(_) => todo!(),
            Entry::Node(arg) => {
                for property in &arg.borrow_mut().iterator.get_curr_node().properties {
                    if(&property.field == &property_name){
                        let value=property.value.clone();
                        return value;
                    }
                }
                //未找到相应的property_name,返回一个默认
                PropertyValue::default()
            },
            Entry::Relationship(arg) => {
                if arg.borrow_mut().iterator.curr_relp.is_none(){return PropertyValue::default();}
                for property in &arg.borrow_mut().iterator.curr_relp.as_ref().unwrap().properties {
                    if(&property.field == &property_name){
                        let value=property.value.clone();
                        return value;
                    }
                }
                //未找到相应的property_name,返回一个默认
                PropertyValue::default()
            },
            Entry::Never => todo!(),
        }
    }
    pub fn to_final_entry(&self)->FinalEntry{
        match self {
            Entry::Constant(arg) => FinalEntry::Constant(arg.clone()),
            Entry::Node(arg) => {
                return FinalEntry::FinalNode(arg.borrow().iterator.get_curr_node().clone());
            },
            Entry::Relationship(arg) => {
                if arg.borrow().iterator.curr_relp.is_some(){return FinalEntry::FinalRelationship(arg.borrow().iterator.curr_relp.as_ref().unwrap().clone());}
                else{return FinalEntry::default();}
            },
            Entry::Never => FinalEntry::default(),
        }
    }
}


#[derive(Default,Debug,Clone,PartialEq)]
pub struct Record {
    pub values:Vec<Entry>,
    pub symbol_table:SymbolTable,
}



impl Record{
    pub fn new(size:usize,symbol_table:&SymbolTable)->Self{
        let mut record=Record::default();
        record.values.resize(size, Entry::default());
        record.symbol_table=symbol_table.clone();
        return record;
    }

    pub fn SetParameter(&mut self,param_tab:ParamTab){
        if !self.symbol_table.is_empty(){
            for param in &param_tab.0{
                if self.symbol_table.symbols.contains_key(param.0){
                    let id=self.symbol_table.symbols.get(param.0).unwrap().id;
                    self.values[id]=Entry::Constant(param.1.clone());
                }
            }
        }
    }

    //将other中有值的value覆盖self
    pub fn merge(&mut self,other:Rc<RefCell<Record>>){
        let other_record=other.borrow_mut();
        if self.values.len()<other_record.values.len(){
            self.values.resize(other_record.values.len(), Entry::default());
        }
        for i in 0..other_record.values.len(){
            if other_record.values[i].get_type()!=RecordEntryType::Never{
                self.values[i]=other_record.values[i].clone();
            }
        }
    }

    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        res.push_str(&self.values[0].print_to_string());
        for i in 1..self.values.len(){
            res.push_str(&format!(",{}",&self.values[i].print_to_string()));
        }
        return res;
    }
    pub fn for_sort_record(final_record:&FinalRecord)->Self{
        let mut record=Record::default();
        for value in &final_record.values{
            match value{
                FinalEntry::Constant(arg) => record.values.push(Entry::Constant(arg.clone())),
                FinalEntry::FinalNode(arg) => {
                    let mut node=Node::default();
                    node.iterator.set_curr_node(arg);
                    node.iterator.set_valid(true);
                    record.values.push(Entry::Node(Rc::new(RefCell::new(node))));
                },
                FinalEntry::FinalRelationship(arg) => {
                    let mut relp=Relationship::default();
                    relp.iterator.curr_relp=Some(arg.clone());
                    record.values.push(Entry::Relationship(Rc::new(RefCell::new(relp))));
                },
                FinalEntry::Never => record.values.push(Entry::Never),
            }
        }
        return record;

    }
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct FinalNode{
    pub vid:i64,
    pub labels:HashSet<String>,
    pub properties:Vec<Property>,// e.g. {name:'Tom Hanks'}, {name:$name}
}

impl FinalNode{
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        if self.labels.is_empty(){res.push_str("null");return res;}
        res.push_str("{");
        res.push_str(&format!("\"vid\":{}, ",self.vid));
        res.push_str(&format!("\"labels\":{:?}",self.labels));
        for prop in &self.properties{
            res.push_str(",");
            res.push_str(&prop.print_to_string());
        }
        res.push_str("}");
        return res;
    }
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct FinalRelationship{
    pub eid:i64,
    pub start_vid:i64,
    pub neighbor_vid:i64,
    pub labels:HashSet<String>,
    pub properties:Vec<Property>,
}

impl FinalRelationship{
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        if self.labels.is_empty(){res.push_str("null");return res;}
        res.push_str("{");
        res.push_str(&format!("\"start vid\":{}, ",self.start_vid));
        res.push_str(&format!("\"eid\":{}, ",self.eid));
        res.push_str(&format!("\"end vid\":{}, ",self.neighbor_vid));
        res.push_str(&format!("\"labels\":{:?}",self.labels));
        for prop in &self.properties{
            res.push_str(",");
            res.push_str(&prop.print_to_string());
        }
        res.push_str("}");
        return res;
    }
}
#[derive(Debug,Clone,PartialEq)]
pub enum FinalEntry{
    Constant(PropertyValue),
    FinalNode(FinalNode),
    FinalRelationship(FinalRelationship),
    Never,
}
impl Default for FinalEntry{
    fn default() -> Self {
        FinalEntry::Never
    }
}
impl FinalEntry{
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        match self{
            FinalEntry::Constant(c) => {
                res.push_str(&c.print_to_string());
            },
            FinalEntry::FinalNode(n) => {
                res.push_str(&(format!("{}",n.print_to_string())));
            },
            FinalEntry::FinalRelationship(r) => {
                res.push_str(&format!("{}",r.print_to_string()));
            },
            FinalEntry::Never => {res.push_str("empty")},
        }
        return res;
    }
    pub fn to_constant(&self)->&PropertyValue{
        if let FinalEntry::Constant(c)=self{
            return c;
        }
        else{panic!("not constant");}
    }
    pub fn is_constant(&self)->bool{
        if let FinalEntry::Constant(_)=self{
            return true;
        }
        return false;
    }
    pub fn to_entry(&self)->Entry{
        match self{
            FinalEntry::Constant(arg) => Entry::Constant(arg.clone()),
            FinalEntry::FinalNode(arg) => {
                let mut node=Node::default();
                node.iterator.set_curr_node(arg);
                node.iterator.set_valid(true);
                Entry::Node(Rc::new(RefCell::new(node)))
            },
            FinalEntry::FinalRelationship(arg) => {
                let mut relp=Relationship::default();
                relp.iterator.curr_relp=Some(arg.clone());
                Entry::Relationship(Rc::new(RefCell::new(relp)))
            },
            FinalEntry::Never => Entry::Never,
        }
    }
}

#[derive(Default,Debug,Clone,PartialEq)]
pub struct FinalRecord{
    pub values:Vec<FinalEntry>,
}

impl FinalRecord{
    pub fn new(record:&Record,runtime_context:&mut RuntimeContext)->Self{
        let mut values=Vec::<FinalEntry>::default();
        for value in &record.values.clone(){
            // println!("value:{:?}",value);
            match value{
                Entry::Constant(c) => {values.push(FinalEntry::Constant(c.clone()))},
                Entry::Node(n) => {
                    if !(n.borrow().iterator.is_valid(runtime_context)){values.push(FinalEntry::FinalNode(FinalNode::default()));}
                    else{values.push(FinalEntry::FinalNode(n.borrow().iterator.get_curr_node().clone()));}
                },
                // Entry::Relationship(r) => values.push(FinalEntry::FinalRelationship(r.borrow_mut().iterator.get_relp().clone())),
                Entry::Relationship(r)=>{
                    if r.borrow().iterator.curr_relp.is_none(){values.push(FinalEntry::FinalRelationship(FinalRelationship::default()));}
                    else{values.push(FinalEntry::FinalRelationship(r.borrow().iterator.curr_relp.clone().unwrap()));}
                },
                Entry::Never => values.push(FinalEntry::Never),
            }
        }
        let mut record=FinalRecord{values};
        // println!("record:{:?}",record);
        return record;
    }
    pub fn print_to_string(&self)->String{
        let mut res=String::default();
        res.push_str(&self.values[0].print_to_string());
        for i in 1..self.values.len(){
            res.push_str(&format!("|{}",&self.values[i].print_to_string()));
        }
        return res;
    }
}