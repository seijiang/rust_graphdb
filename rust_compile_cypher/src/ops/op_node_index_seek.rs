use std::{cell::RefCell, rc::Rc, any::Any};
use crate::typedef::{SymbolTable, Node, RuntimeContext, VertexIndexIterator, Record, Entry, PropertyType, PropertyValue, NodeKey, NodeValue, IteratorWrapper, VertexIterator};
use super::{OpBase,Ops, OpType,OpResult, ForRRDOps};

#[derive(Default,Debug,Clone)]
pub struct OpNodeIndexSeek{
    pub op_base:OpBase,
    pub name:String,
    pub node:Rc<RefCell<Node>>,
    pub symbol_table:SymbolTable,
    pub target_value:Vec<PropertyValue>,
    pub node_record_index:usize,
    pub record_length:usize,
    pub field:String,
    pub consuming:bool,
    pub value_index:usize,
    pub vit:VertexIndexIterator,
    pub target_labels:Vec<String>,
    pub target_label_idx:usize,
}

impl OpNodeIndexSeek{
    pub fn new(node:Rc<RefCell<Node>>,symbol_table:&SymbolTable)->Self{
        let mut op_node_index_seek=OpNodeIndexSeek::default();
        op_node_index_seek.name="node_index_seek".to_string();
        op_node_index_seek.node=node.clone();
        op_node_index_seek.symbol_table=symbol_table.clone();
        
        op_node_index_seek.op_base.modifies.push(node.borrow().name.clone());
        assert!(symbol_table.symbols.contains_key(&node.borrow().name));
        op_node_index_seek.node_record_index=symbol_table.symbols.get(&node.borrow().name).unwrap().id;
        op_node_index_seek.record_length=symbol_table.symbols.len();
        op_node_index_seek.value_index=0;
        return op_node_index_seek;
    }
    // pub fn print(&self,height:i64)->String{
    //     let mut space="".to_string();
    //     for i in 0..height{
    //         space.push_str("  ");
    //     }
    //     let mut res=String::default();
    //     res.push_str(&(space.clone()+"OpNodeIndexSeek:\n"));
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

impl Ops for OpNodeIndexSeek{
    fn initialize(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        //为算子分配一个record
        self.op_base.record=Rc::new(RefCell::new(Record::new(self.record_length,&self.symbol_table)));
        
        self.op_base.record.borrow_mut().values[self.node_record_index]=Entry::Node(self.node.clone());

        let binding = self.node.clone();
        let labels=&binding.borrow_mut().labels.clone();
        //设置node的迭代器
        let cursor_index=self.node.borrow_mut().cursor_index;
        self.node.clone().borrow_mut().iterator=IteratorWrapper::VertexIterator(VertexIterator{ curr_node: Default::default(), valid: false, cursor_index: cursor_index });
        if !self.node.borrow_mut().iterator.initialize(runtime_context){return OpResult::Depleted;}
        //获取property的字段
        let properties=&self.node.borrow_mut().properties.clone();
        let property=properties.get(0).unwrap();
        if let PropertyType::Never =  property.property_type {
            self.field=property.field.clone();
        }
        //添加目标值
        match property.property_type {
            PropertyType::Parameter => {
                //todo：runtime中找到参数表，获取相应的值
            },
            PropertyType::Value => {
                self.target_value.push(property.value.clone());
            },
            PropertyType::Variable => todo!(),
            _=> {},
        }
        assert!(!self.target_value.is_empty());
        let value=self.target_value.get(0).unwrap();
        //todo:应该加入一个lgraph transaction
        if(!labels.is_empty()){
            //初始化一个索引迭代器
            self.vit=VertexIndexIterator::new(&labels[0],&property.field,value,value,false,);
            if !self.vit.initialize(runtime_context){
                // println!("err init");
                return OpResult::Depleted;
            }
            //println!("init ok");
        }else{
            //todo:weak index iterator?
            self.target_labels=runtime_context.get_vertex_labels().into_iter().collect();
            //初始化一个索引迭代器
            // println!("target labels:{:?}",self.target_labels);
            self.vit=VertexIndexIterator::new(&self.target_labels[0],&property.field,value,value,false,);
            while !self.vit.initialize(runtime_context){
                self.target_label_idx+=1;
                if self.target_label_idx==self.target_labels.len(){
                    return OpResult::Depleted;
                }
                let binding=self.node.clone();
                binding.borrow_mut().labels.pop();
                let temp=self.target_labels[self.target_label_idx].clone();
                self.node.clone().borrow_mut().labels.push(temp);
                self.vit=VertexIndexIterator::new(&self.target_labels[self.target_label_idx],&property.field,value,value,false,);
            }
        }
        self.consuming=false;
        return OpResult::Consuming;
    }
    fn consume(&mut self,runtime_context:&mut RuntimeContext)->OpResult {
        if(self.hand_off(runtime_context)==OpResult::Consuming){
            return OpResult::Consuming;
        }
        let value=self.target_value.get(self.value_index).unwrap();
        let binding = self.node.clone();
        let properties=&binding.borrow_mut().properties.clone();
        let property=properties.get(0).unwrap();
         //更新targe labels
         while(self.target_label_idx+1<self.target_labels.len()){
            self.target_label_idx+=1;
            self.node.clone().borrow_mut().labels.pop();
            let temp=self.target_labels[self.target_label_idx].clone();
            self.node.clone().borrow_mut().labels.push(temp);
            // println!("node:{:?}",self.node);
            if !self.node.clone().borrow_mut().iterator.initialize(runtime_context){return OpResult::Depleted;}
            self.vit=VertexIndexIterator::new(&self.target_labels[self.target_label_idx],&property.field,value,value,false,);
            // println!("idx {:?}",self.target_label_idx);
            let res=self.vit.initialize(runtime_context);
            // println!("init res:{:?}",res,);
            //若迭代器合法，则返回ok
            if(self.vit.is_valid()){
                self.node.clone().borrow_mut().iterator.goto(runtime_context,self.vit.vid);
                return OpResult::Consuming;
            }
        }
        //根据剩余的target values刷新迭代器
        while(self.value_index+1 < self.target_value.len()){
            self.value_index+=1;
            self.target_label_idx=0;
            let value=self.target_value.get(self.value_index).unwrap();
            if(!self.node.borrow().labels.is_empty()){
                let properties=&self.node.borrow_mut().properties.clone();
                let property=properties.get(0).unwrap();
                //重新初始化索引迭代器
                self.vit=VertexIndexIterator::new(&self.node.borrow().labels[0],&property.field,value,value,false);
                self.vit.initialize(runtime_context);
            }else{
                let binding = self.node.clone();
                let properties=&binding.borrow_mut().properties;
                let property=properties.get(0).unwrap();

                //重新初始化索引迭代器
                self.vit=VertexIndexIterator::new(&self.target_labels[self.target_label_idx],&property.field,value,value,false);
                self.vit.initialize(runtime_context);
                while !self.vit.initialize(runtime_context){
                    self.target_label_idx+=1;
                    if self.target_label_idx==self.target_labels.len(){
                        break;
                    }
                    self.vit=VertexIndexIterator::new(&self.target_labels[self.target_label_idx],&property.field,value,value,false);
                }
            }
            //若迭代器合法，则返回ok
            if(self.vit.is_valid()){
                self.node.clone().borrow_mut().iterator.goto(runtime_context,self.vit.vid);
                return OpResult::Consuming;
            }
        }
        return OpResult::Depleted;
    }
    fn reset(&mut self,complete:bool,runtime_context:&mut RuntimeContext)->OpResult {
        self.consuming=false;
        let labels=self.node.borrow_mut().labels.clone();
        let properties=&self.node.borrow_mut().properties;
        let property=properties.get(0).unwrap();
        let value=self.target_value.get(0).unwrap();
        self.vit=VertexIndexIterator::new(&labels[0],&property.field,value,value,false,);
        self.vit.initialize(runtime_context);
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
    //应在算子进行初始化后进行打印
    fn dump_node(&self,height:i64)->String{
        let mut space="".to_string();
        for i in 0..height{
            space.push_str("  ");
        }
        let mut res=space;
        res.push_str("node_index_seek:[");
        res.push_str(&self.node.borrow().name);
        res.push_str("] ");
        res.push_str(&self.field);
        res.push_str("In [");
        for value in &self.target_value {
            res.push_str(&value.print_to_string());
            res.push_str(",");
        }
        if !self.target_value.is_empty(){
            res.pop();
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
        return OpType::NodeIndexSeek;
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

impl OpNodeIndexSeek{
    // //根据获取到的id、label进行查找，获取Node
    // fn load_node(&mut self,rt:&mut RuntimeContext){
    //     let key=NodeKey{ vid:self.vit.vid };
    //     let mdb_key=bincode::serialize(&key).unwrap();
    //     rt.vertex_cursors.get_mut(0).unwrap().as_mut().unwrap().to_key(&mdb_key);
    //     //rt.vertex_cursor.as_mut().unwrap().to_key(&mdb_key);

    //     let value=&rt.vertex_cursors.get_mut(0).unwrap().as_mut().unwrap().get_value::<Vec<u8>>().unwrap();
    //     let node_value:NodeValue=bincode::deserialize(&value).unwrap();
    //     // let mut node=Node::default();
    //     self.node.borrow_mut().labels=node_value.labels.into_iter().collect::<Vec::<String>>();
    //     self.node.borrow_mut().properties=Default::default();
    //     for csv_property in &node_value.properties{
    //         let mut property=Property::default();
    //         property.property_type=PropertyType::Value;
    //         property.field=csv_property.0.clone();
    //         property.value=PropertyValue::String(csv_property.1.0.clone());
    //         self.node.properties.push(property);
    //     }

    // }
    //带是否需要刷新迭代器状态的移动
    fn hand_off(&mut self,runtime_context:&mut RuntimeContext)->OpResult{
        if !self.vit.is_valid(){
            return OpResult::Refresh;
        }
        if(!self.consuming){
            self.consuming=true;
            //println!("node index key1:{:?},value:{:?}",self.vit.get_key(runtime_context),self.vit.vid);
            // self.node.borrow_mut().vid=self.vit.vid.clone();
            self.node.borrow_mut().iterator.goto(runtime_context,self.vit.vid);
            //println!("node :{:?}",self.node);
            return OpResult::Consuming;
        }
        // runtime_context.vit.as_mut().unwrap().next();
        self.vit.next(runtime_context);
        if self.vit.is_valid(){
            //println!("node index key2:{:?},value:{:?}",self.vit.get_key(runtime_context),self.vit.vid);
            // self.node.borrow_mut().vid=self.vit.vid.clone();
            self.node.borrow_mut().iterator.goto(runtime_context,self.vit.vid);
            //println!("node :{:?}",self.node);
            return OpResult::Consuming;
        }
        return OpResult::Refresh;
    }
}