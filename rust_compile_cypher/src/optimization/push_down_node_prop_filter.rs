use std::{cell::RefCell, rc::Rc};
use crate::{ops::ForRRDOps,execution_plan::ExecutionPlan, ops::{Ops, OpType, OpFilter, OpAllNodeScan, OpNodeByLabelScan, OpNodeIndexSeek}, typedef::{PropertyValue, Node, SymbolTable, FilterType, Filter, LogicalOp, RangeFilter, CompareOp, Property, PropertyType}};

/*
对于只有and且单个filter为range filter的filter,将其中第一个filter下推成node index seek
TODO:改变filter,目前不改因为做filter时间不长且语义相同
多个filter:
    Before:

    Produce Results
        Project [n]
            Filter [{n.name = Vanessa Redgrave && n.id=1}]
                All Node Scan [n]

    After:

    Produce Results
        Project [n]
            Filter [{n.name = Vanessa Redgrave && n.id=1}]
                Node Index Seek [n] name IN [Vanessa Redgrave]

单个filter:
    Before:

    Produce Results
        Project [n]
            Filter [{n.name = Vanessa Redgrave}]
                All Node Scan [n]

    After:

    Produce Results
        Project [n]
                Node Index Seek [n] name IN [Vanessa Redgrave]
*/

impl ExecutionPlan{
    pub fn push_down_node_prop_filter(&mut self){
        let mut op_filter=self.root.clone().unwrap();
        let mut field=String::default();
        let mut values=Vec::<PropertyValue>::default();
        if Self::find_node_prop_filter(self.root.clone().unwrap(), &mut op_filter, &mut field, &mut values){
            // println!("push filter1:{:?}",op_filter);
            let mut node:Rc<RefCell<Node>>;
            let mut symbol_table:SymbolTable=Default::default();
            let mut child=op_filter.borrow_mut().as_any().downcast_mut::<OpFilter>().unwrap().op_base.children[0].clone();
            match child.get_type(){
                OpType::AllNodeScan=>{
                    node=child.borrow_mut().as_any().downcast_mut::<OpAllNodeScan>().unwrap().node.clone();
                    symbol_table=child.borrow_mut().as_any().downcast_mut::<OpAllNodeScan>().unwrap().symbol_table.clone();
                }
                OpType::NodeByLabelScan=>{
                    node=child.borrow_mut().as_any().downcast_mut::<OpNodeByLabelScan>().unwrap().node.clone();
                    symbol_table=child.borrow_mut().as_any().downcast_mut::<OpNodeByLabelScan>().unwrap().symbol_table.clone();
                }
                _=>{panic!("impossible")}
            }
            node.borrow_mut().properties.push(Property{ field:field.clone(),value:values[0].clone(),property_type:PropertyType::Value });
            let mut op_node_index_seek=Rc::new(RefCell::new(OpNodeIndexSeek::new(node.clone(), &symbol_table)));
            if values.len()>1{
                //todo
                return;
                let old_child=op_filter.get_children()[0].clone();
                op_filter.remove_child(old_child.clone());
                op_filter.add_child(op_node_index_seek);
                drop(old_child);
            }
            else{
                let mut parent=op_filter.borrow().get_parent().clone().unwrap();
                op_node_index_seek.borrow_mut().set_parent(parent.clone());
                parent.remove_child(op_filter.clone());
                parent.add_child(op_node_index_seek);
                drop(op_filter);
            }
        }
    }

    pub fn find_node_prop_filter(root:Rc<RefCell<dyn Ops>>,mut op_filter:&mut Rc<RefCell<dyn Ops>>,field:&mut String,values:&mut Vec<PropertyValue>)->bool{
        if root.get_type()==OpType::Filter
            && root.get_children().len()==1 
            && (root.get_children()[0].get_type()==OpType::AllNodeScan
            ||root.get_children()[0].get_type()==OpType::NodeByLabelScan){
                // println!("push yooo");
                (*op_filter)=root.clone();
                // println!("push filter:{:?}",op_filter);
                if Self::check_node_prop_filter(op_filter.clone(), field, values){return true;}
            }
        else{
            for child in root.get_children(){
                if Self::find_node_prop_filter(child.clone(), &mut op_filter,field, values){return true;}
            }
        }
        return false;
    }

    pub fn check_node_prop_filter(op_filter:Rc<RefCell<dyn Ops>>,field:&mut String,values:&mut Vec<PropertyValue>)->bool{
        let filter=op_filter.borrow_mut().as_any().downcast_mut::<OpFilter>().unwrap().filter.clone().borrow().clone();
        if let Filter::RangeFilter(range_filter)=&filter{
            if Self::get_value_from_range_filter(range_filter, field, values){return true;}
        }
        else if let Filter::InFilter(in_filter)=filter{
            if in_filter.arith_expr_left.is_opreand(){
                if in_filter.arith_expr_left.to_operand().is_variadic(){
                    *field=in_filter.arith_expr_left.to_operand().to_variadic().prop_name.clone();
                    if field.is_empty(){return false;}
                    let right=&in_filter.arith_expr_right.to_operand().to_constant().constant;
                    if !right.is_list(){todo!("in_filter need list")}
                    for value in right.to_list(){
                        values.push(value.clone());
                    }
                    return true;
                }
            }
        }
        else if let Filter::Binary(left, right, logical_op)=filter{
            if logical_op==LogicalOp::LBR_AND{
                if !(left.is_logical_op_only_and()&&right.is_logical_op_only_and()){return false;}
                if right.get_type()!=FilterType::RANGE_FILTER{return false;}
                if !Self::get_value_from_range_filter(right.to_range_filter(), field, values){return false;}
                let mut left_filter=left.clone();
                while left_filter.get_type()==FilterType::BINARY{
                    if left_filter.to_binary().right.get_type()!=FilterType::RANGE_FILTER{return false;}
                    if !Self::get_value_from_range_filter(left_filter.to_binary().right.to_range_filter(), field, values){return false;}
                    left_filter=left_filter.to_binary().left;
                }
                if left_filter.get_type()!=FilterType::RANGE_FILTER{return false;}
                if !Self::get_value_from_range_filter(left_filter.to_range_filter(), field, values){return false;}
                values.reverse();
                return true;
            }
        }
        return false;
    }

    //类似n.id=1这种
    //点的prop等于constant
    pub fn get_value_from_range_filter(range_filter:&RangeFilter,field:&mut String,mut values:&mut Vec<PropertyValue>)->bool{
        if range_filter.arith_expr_left.is_opreand()&&range_filter.compare_op==CompareOp::LBR_EQ
            && range_filter.arith_expr_right.is_opreand(){
                if range_filter.arith_expr_left.to_operand().is_variadic()&&range_filter.arith_expr_right.to_operand().is_constant(){
                    (*field)=range_filter.arith_expr_left.to_operand().to_variadic().prop_name.clone();
                    if field.is_empty(){return false;}
                    values.push(range_filter.arith_expr_right.to_operand().to_constant().constant.clone());
                    // println!("push field,value:{},{:?}",field,values);
                    return true;
                }
            }
        return false;
    }
}