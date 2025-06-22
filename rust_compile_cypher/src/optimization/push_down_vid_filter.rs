use std::{cell::RefCell, rc::Rc};
use crate::{ops::ForRRDOps,execution_plan::ExecutionPlan, ops::{Ops, OpType, OpFilter, OpAllNodeScan, OpNodeByLabelScan, OpNodeIndexSeek, OpNodeByIdSeek}, typedef::{PropertyValue, Node, SymbolTable, FilterType, Filter, LogicalOp, RangeFilter, CompareOp, Property, PropertyType}};

/*
 Plan before optimization:
    Produce Results
        Project [n]
            Filter [{id(false,n) = 1}]
                All Node Scan [n]
 
 Plan after optimization:
    Produce Results
        Project [n]
            Node By Id Seek[1,]
*/

impl ExecutionPlan{
    pub fn push_down_vid_filter(&mut self){
        let mut op_filter=self.root.clone().unwrap();
        let mut field=String::default();
        let mut vids=Vec::<i64>::default();
        if Self::find_vid_filter(self.root.clone().unwrap(), &mut op_filter, &mut vids){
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
            // node.borrow_mut().properties.push(Property{ field:field.clone(),value:vids[0].clone(),property_type:PropertyType::Value });
            let mut parent=op_filter.borrow().get_parent().clone().unwrap();
            let mut op_node_id_seek=Rc::new(RefCell::new(OpNodeByIdSeek::new(&vids,node.clone(), &symbol_table)));
            op_node_id_seek.borrow_mut().set_parent(parent.clone());
            parent.remove_child(op_filter.clone());
            parent.add_child(op_node_id_seek);
            drop(op_filter);
        }
    }

    pub fn find_vid_filter(root:Rc<RefCell<dyn Ops>>,mut op_filter:&mut Rc<RefCell<dyn Ops>>,vids:&mut Vec<i64>)->bool{
        if root.get_type()==OpType::Filter
            && root.get_children().len()==1 
            && (root.get_children()[0].get_type()==OpType::AllNodeScan
            ||root.get_children()[0].get_type()==OpType::NodeByLabelScan){
                // println!("push yooo");
                (*op_filter)=root.clone();
                // println!("push filter:{:?}",op_filter);
                if Self::check_vid_filter(op_filter.clone(), vids){return true;}
            }
        else{
            for child in root.get_children(){
                if Self::find_vid_filter(child.clone(), &mut op_filter, vids){return true;}
            }
        }
        return false;
    }

    pub fn check_vid_filter(op_filter:Rc<RefCell<dyn Ops>>,vids:&mut Vec<i64>)->bool{
        let filter=op_filter.borrow_mut().as_any().downcast_mut::<OpFilter>().unwrap().filter.clone().borrow().clone();
        if let Filter::RangeFilter(range_filter)=&filter{
            if Self::get_vid_from_range_filter(range_filter, vids){return true;}
        }
        else if let Filter::InFilter(in_filter)=filter{
            if !in_filter.arith_expr_left.is_opreand(){
                if in_filter.arith_expr_left.to_op().is_func(){
                    if in_filter.arith_expr_left.to_op().to_func().name=="id"{
                        let value=&in_filter.arith_expr_right.to_operand().to_constant().constant;
                        if !value.is_list(){todo!("Now in filter need right list")}
                        for id in value.to_list(){
                            if id.is_integer(){vids.push(id.to_integer());}
                        }
                        return true;
                    }
                }
            }
        }
        //目前处理全or形式
        //id(n)=1 OR id(n)=2 OR id(n)=3
        //在遍历parse tree时从左向右,左边优先级高
        else if let Filter::Binary(left, right, logical_op)=filter{
            if logical_op==LogicalOp::LBR_OR{
                if !(left.is_logical_op_only_or()&&right.is_logical_op_only_or()){return false;todo!()}
                if !(right.get_type()==FilterType::RANGE_FILTER){return false;}
                if !Self::get_vid_from_range_filter(right.to_range_filter(), vids){return false;}
                let mut left_filter=left.clone();
                while left_filter.get_type()==FilterType::BINARY{
                    if left_filter.to_binary().right.get_type()!=FilterType::RANGE_FILTER{return false;}
                    if !Self::get_vid_from_range_filter(left_filter.to_binary().right.to_range_filter(), vids){return false;}
                    left_filter=left_filter.to_binary().left;
                }
                if left_filter.get_type()!=FilterType::RANGE_FILTER{return false;}
                if !Self::get_vid_from_range_filter(left_filter.to_range_filter(), vids){return false;}
                vids.reverse();
                return true;
            }
        }
        return false;
    }

    //类似id(n)=1这种
    pub fn get_vid_from_range_filter(range_filter:&RangeFilter,mut vids:&mut Vec<i64>)->bool{
        if !range_filter.arith_expr_left.is_opreand()&&range_filter.compare_op==CompareOp::LBR_EQ
            && range_filter.arith_expr_right.is_opreand(){
                if range_filter.arith_expr_left.to_op().is_func()&&range_filter.arith_expr_right.to_operand().is_constant(){
                    if range_filter.arith_expr_left.to_op().to_func().name=="id"&&range_filter.arith_expr_right.to_operand().to_constant().constant.is_integer(){
                        vids.push(range_filter.arith_expr_right.to_operand().to_constant().constant.to_integer());
                        return true;
                    }
                }
            }
        return false;
    }
}