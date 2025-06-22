use std::any::{Any,TypeId};
use std::cell::{RefCell, Ref, RefMut};
use std::rc::Rc;
use std::marker::Sized;

use antlr_rust::CoerceTo;

use crate::typedef::*;
use crate::ops::*;

// pub fn borrow_downcast<T: Ops>(cell: &RefCell<dyn Ops>)->Option<Ref<T>> {
//     let r = cell.borrow();
//     if (*r).type_id() == TypeId::of::<T>() {
//         Some(Ref::map(r, |x| x.downcast_ref::<T>().unwrap()))
//     } else {
//         None
//     }
// }

// pub fn borrow_downcast_mut<T: Ops>(cell: &RefCell<dyn Ops>)->Option<RefMut<T>> {
//     let r = cell.borrow_mut();
//     if (*r).type_id() == TypeId::of::<T>() {
//         Some(RefMut::map(r, |x| x.downcast_mut::<T>().unwrap()))
//     } else {
//         None
//     }
// }

#[derive(Default,Debug,Clone)]
pub struct ExecutionPlan{
    //pub op_tree:OpBase,
    pub root:Option<Rc<RefCell<dyn Ops>>>,
    pub result_info:ResultSetInfo,
}

impl ExecutionPlan{
    //寻找op tree中有无某种类型的节点,有则返回该节点,没有则返回一个空节点.
    pub fn find_op_type(root:Rc<RefCell<dyn Ops>>,op_type:OpType)->Rc<RefCell<dyn Ops>>{
        if root.is_empty(){return root;}
        else{
            if root.get_type()==op_type{return root;}
            for child in root.get_children(){
                let op=Self::find_op_type(child, op_type.clone());
                if !op.is_empty(){return op;}
            }
        }
        return Rc::new(RefCell::new(OpBase::default()));
    }

    //找唯一的叶子节点
    pub fn locate_tap(root:Rc<RefCell<dyn Ops>>)->Option<Rc<RefCell<dyn Ops>>>{
        if root.is_empty()||root.get_children().len()>1{return None;}
        if root.get_children().is_empty(){return Some(root);}
        return Self::locate_tap(root.get_children()[0].clone());
    }
    //找到所有叶子节点,加入taps
    pub fn stream_taps(root:Rc<RefCell<dyn Ops>>,mut taps:Vec<Rc<RefCell<dyn Ops>>>)->Vec<Rc<RefCell<dyn Ops>>>{
        if root.is_empty(){return taps;}
        if(root.get_children().is_empty()){taps.push(root.clone());}
        else{
            for child in root.get_children(){
                taps=Self::stream_taps(child.clone(), taps);
            }
        }
        return taps;
    }

    //找到所有argument节点,加入args
    pub fn stream_args(root:Rc<RefCell<dyn Ops>>,mut args:Vec<Rc<RefCell<dyn Ops>>>)->Vec<Rc<RefCell<dyn Ops>>>{
        if root.is_empty(){return args;}
        if(root.get_type()==OpType::Argument){args.push(root.clone());}
        for child in root.get_children(){
            args=Self::stream_args(child.clone(), args);
        }
        return args;
    }

    //检查每个single query，有相同的返回列
    pub fn check_union_return(regular_query:&RegularQuery)->bool{
        let mut ret=ReturnClause::default();
        if !regular_query.single_querys.is_empty(){
            let last_part=regular_query.single_querys[0].query_parts.last().unwrap();
            if last_part.return_clause.is_some(){ret=last_part.return_clause.clone().unwrap();}
        }
        for i in 1..regular_query.single_querys.len(){
            let last_part=regular_query.single_querys[i].query_parts.last().unwrap();
            let last_ret=last_part.return_clause.clone();
            if last_ret.is_none(){return false;}
            let ret_items=ret.projection_body.return_items.clone();
            let last_ret_items=last_ret.unwrap().projection_body.return_items.clone();
            if ret_items.len()==0||last_ret_items.len()==0||ret_items.len()!=last_ret_items.len(){
                return false;
            }
            for j in 0..ret_items.len(){
                let expr1=ret_items[j].expr.clone();
                let v1=ret_items[j].as_variable.clone();
                let mut s1:String;
                if v1.is_empty(){s1=expr1.to_String();}
                else {s1=v1;}
                let expr2=last_ret_items[j].expr.clone();
                let v2=last_ret_items[j].as_variable.clone();
                let mut s2:String;
                if v2.is_empty(){s2=expr2.to_String();}
                else {s2=v2;}
                if(s1!=s2){return false;}
            }
        }
        return true;
    }

    //对于argument节点,如果在match子句中,则会重复建立,所以要避免这种情况
    //就是对于match (n) with n match (n) return n,后一个part的match没必要建立scan节点,用之前的结果就行
    pub fn skip_hanging_argument_op(pattern_graph:PatternGraph,symbol_table:SymbolTable)->bool{
        for symbol in &symbol_table.symbols{
            if symbol.1.scope==SymbolNodeScope::Argument && symbol.1._type==SymbolNodeType::Node{
                if pattern_graph.node_map.contains_key(symbol.0){
                    if pattern_graph.get_node(*pattern_graph.node_map.get(symbol.0).unwrap()).unwrap().borrow().derivation==Derivation::MATCHED
                        {return true;}
                }
            }
        }
        for node in &pattern_graph.nodes{
            if !node.borrow().properties.is_empty()&& node.borrow().properties[0].property_type==PropertyType::Variable{
                if symbol_table.symbols.contains_key(&node.borrow().properties[0].to_string()){
                    let scope=&symbol_table.symbols.get(&node.borrow().properties[0].to_string()).unwrap().scope;
                    if *scope==SymbolNodeScope::Argument || *scope==SymbolNodeScope::DerivedArgument{
                        return true;
                    }
                }
            }
        }
        return false;
    }

    pub fn has_argument(symbol_table:SymbolTable)->bool{
        for symbol in &symbol_table.symbols{
            if symbol.1.scope==SymbolNodeScope::Argument{
                return true;
            }
        }
        return false;
    }
    //对于某点的多属性的查询,即match (n:User{id:1,login:"Julian"}) return n
    //把第一个属性用于node_index_seek的属性索引,其余属性使用filter过滤
    //该函数为其余属性添加filter op
    pub fn add_filter_for_index_seek(query_part:&QueryPart,symbol_table:&SymbolTable,node:Rc<RefCell<Node>>,vec_ops:&mut Vec<Rc<RefCell<dyn Ops>>>)->Rc<RefCell<dyn Ops>>{
        let properties=node.borrow().properties.clone();
        let arith_left=ArithExprNode::new(&ExprType::Property { property_name: properties[1].field.clone(), variable: Box::new(ExprType::Variable { variable_name: node.borrow().name.clone() }) }, symbol_table);
        let arith_right=ArithExprNode::new(&properties[1].value.to_expr(), symbol_table);
        let mut filter=Filter::RangeFilter(RangeFilter { compare_op: CompareOp::LBR_EQ, arith_expr_left: arith_left, arith_expr_right: arith_right });
        for i in 2..properties.len(){
            let arith_left=ArithExprNode::new(&ExprType::Property { property_name: properties[i].field.clone(), variable: Box::new(ExprType::Variable { variable_name: node.borrow().name.clone() }) }, symbol_table);
            let arith_right=ArithExprNode::new(&properties[i].value.to_expr(), symbol_table);
            let range_filter=Filter::RangeFilter(RangeFilter { compare_op: CompareOp::LBR_EQ, arith_expr_left: arith_left, arith_expr_right: arith_right });
            filter=Filter::Binary(Box::new(filter), Box::new(range_filter), LogicalOp::LBR_AND);
        }
        let mut filter_op=Rc::new(RefCell::new(OpFilter::new(Rc::new(RefCell::new(filter)))));
        return filter_op;
    }


    //对expand ops的第一个点添加scan op
    pub fn add_scan_op(query_part:&QueryPart,symbol_table:SymbolTable,node:Rc<RefCell<Node>>,vec_ops:&mut Vec<Rc<RefCell<dyn Ops>>>,skip_arg_op:bool){
        if !symbol_table.symbols.contains_key(&node.borrow().name){
            panic!("Unknown variable: {}",node.borrow().name);
        }
        let mut scan_op:Rc<RefCell<dyn Ops>>;
        let mut filter_op:Rc<RefCell<dyn Ops>>;
        scan_op=Rc::new(RefCell::new(OpBase::default()));
        filter_op=Rc::new(RefCell::new(OpBase::default()));
        let mut property:Property;
        if node.borrow().properties.is_empty(){property=Property::default();}
        else {property=node.borrow().properties[0].clone();}
        let has_argument=Self::has_argument(symbol_table.clone());
        let several_property=node.borrow().properties.len()>1;
        if !has_argument{
            //没有argument
            if property.property_type==PropertyType::Value ||property.property_type==PropertyType::Parameter{
                scan_op=Rc::new(RefCell::new(OpNodeIndexSeek::new(node.clone(),&symbol_table)));
            }
            else if property.property_type==PropertyType::Variable{
                scan_op=Rc::new(RefCell::new(OpNodeIndexSeekDynamic::new(node.clone(),&symbol_table)));
                if !symbol_table.symbols.contains_key(&property.to_string()){
                    panic!("Unknown variable: {}",property.to_string());
                }
                //没有argument的话目前prop中的variable类型来源于unwind子句
                if query_part.unwind_clause.is_none(){todo!("not implemented yet")}
            }
            if several_property{
                filter_op=Self::add_filter_for_index_seek(query_part, &symbol_table, node.clone(), vec_ops);
            }
            if scan_op.is_empty(){
                if !node.borrow().labels.is_empty(){
                    scan_op=Rc::new(RefCell::new(OpNodeByLabelScan::new(node.clone(),&symbol_table)));
                }
                else{
                    scan_op=Rc::new(RefCell::new(OpAllNodeScan::new(node.clone(),&symbol_table)));
                }
            }
            vec_ops.push(scan_op);
            if several_property{
                vec_ops.push(filter_op);
            }
        }
        else{
            if symbol_table.symbols.get(&node.borrow().name).unwrap().scope==SymbolNodeScope::Argument{
                if skip_arg_op{return}
                scan_op=Rc::new(RefCell::new(OpArgument::new(&symbol_table)));
            }
            else  if(property.property_type==PropertyType::Value || property.property_type==PropertyType::Parameter){
                scan_op=Rc::new(RefCell::new(OpNodeIndexSeekDynamic::new(node.clone(),&symbol_table)));
                vec_ops.push(Rc::new(RefCell::new(OpArgument::new(&symbol_table))));
            }
            else if property.property_type==PropertyType::Variable{
                scan_op=Rc::new(RefCell::new(OpNodeIndexSeekDynamic::new(node.clone(),&symbol_table)));
                if !symbol_table.symbols.contains_key(&property.to_string()){
                    panic!("Unknown variable: {}",property.to_string());
                }
                let scope=&symbol_table.symbols.get(&property.to_string()).unwrap().scope;
                if *scope==SymbolNodeScope::Argument{
                    vec_ops.push(Rc::new(RefCell::new(OpArgument::new(&symbol_table))));
                }
                else if *scope==SymbolNodeScope::DerivedArgument{
                    if query_part.unwind_clause.is_none(){todo!("not implemented yet");}
                }
                else{
                    if query_part.unwind_clause.is_none(){todo!("not implemented yet");}
                }
            }
            if several_property{
                filter_op=Self::add_filter_for_index_seek(query_part, &symbol_table, node.clone(), vec_ops);
            }
            if scan_op.borrow_mut().get_type()==OpType::Never{
                if node.borrow().labels.is_empty(){
                    scan_op=Rc::new(RefCell::new(OpAllNodeScanDynamic::new(node,&symbol_table)));
                }
                else{
                    scan_op=Rc::new(RefCell::new(OpNodeByLabelScanDynamic::new(node,&symbol_table)));
                }
                vec_ops.push(Rc::new(RefCell::new(OpArgument::new(&symbol_table))));
            }
            vec_ops.push(scan_op);
            if several_property{
                vec_ops.push(filter_op);
            }
        }
    }

    //将vec<ops>变为树结构
    pub fn single_branch_connect(mut vec_ops:&mut Vec<Rc<RefCell<dyn Ops>>>)->Option<Rc<RefCell<dyn Ops>>>{
        if vec_ops.is_empty(){return None;}
        for i in 0..vec_ops.len()-1{
            let mut parent=vec_ops[i].clone();
            let mut child=vec_ops[i+1].clone();
            parent.add_child(child);
        }
        return Some(vec_ops[0].clone());
    }
    //更新root
    pub fn update_stream_root(root:Rc<RefCell<dyn Ops>>,new_root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        if !root.is_empty(){
            if(root.get_parent().is_some()||new_root.get_parent().is_some()){
                panic!("not root!");
            }
            let mut tail=new_root.clone();
            while(!tail.get_children().is_empty()){
                if tail.get_children().len()>1 ||tail.get_type()==OpType::CartesianProduct
                    || tail.get_type()==OpType::Apply{
                        todo!("not implemented yet");
                    }
                tail=tail.get_children()[0].clone();
            }
            tail.add_child(root.clone());
        }
        return new_root;
    }
        
    //将两颗op树合并成一颗
    pub fn connect(left:Rc<RefCell<dyn Ops>>,right:Rc<RefCell<dyn Ops>>,pattern_graph:&PatternGraph)->Rc<RefCell<dyn Ops>>{
        let mut taps=Vec::<Rc<RefCell<dyn Ops>>>::default();
        taps=Self::stream_taps(right.clone(), taps);
        if(taps.len()==1 && !taps[0].is_scan()){
            if(taps[0].get_type() == OpType::Project && left.get_type() ==OpType::Project){
                let mut parent=taps[0].get_parent().expect("不存在父节点!");
                parent.remove_child(taps[0].clone());
                parent.add_child(left);
            }else{
                taps[0].add_child(left.clone());
            }
        }else{
            // let mut connection=Rc::new(RefCell::new(dyn Ops::default()));
            let mut connection:Rc<RefCell<dyn Ops>>;
            let mut args:Vec<Rc<RefCell<dyn Ops>>>=Default::default();
            args=Self::stream_args(right.clone(), args);
            if(args.is_empty()){
                connection=Rc::new(RefCell::new(OpCartesianProduct::new()));
            }else{
                if args.len()>1{todo!("not implemented yet");}
                connection=Rc::new(RefCell::new(OpApply::new(args[0].clone(),pattern_graph)));
            }
            let mut stream_root=right.clone();
            while(!stream_root.is_stream_root()){
                if(stream_root.clone().get_children().len()!=1){
                    todo!();
                }
                stream_root=stream_root.clone().get_children().get(0).unwrap().clone();
            }
            assert!(stream_root.is_stream_root());
            stream_root.add_child(left);
            stream_root.push_in_between(connection);
        }
        return right;
    }

    //重构alias_id_map for operations on top of project/aggregate
    pub fn realign_alias_id(mut root:Rc<RefCell<dyn Ops>>,symbol_table:&SymbolTable)->Rc<RefCell<dyn Ops>>{
        let mut op=root.clone();
        while !op.is_empty(){
            match op.get_type(){
                OpType::Aggregate => {return root;},
                OpType::Project => {return root;},
                OpType::CartesianProduct => {return root;},
                OpType::Apply => {return root;},
                OpType::Filter => {
                    match op.borrow_mut().as_any().downcast_mut::<OpFilter>(){
                        Some(arg)=>{arg.filter.borrow_mut().realign_alias_id(symbol_table);}
                        None=>panic!("not filter")
                    }
                },
                OpType::Distinct => break,
                OpType::Limit => break,
                OpType::Skip => break,
                OpType::Sort => break,
                _=>todo!("not implemented yet")
            }
            assert!(op.get_children().len()==1);
            op=op.get_children()[0].clone();
        }
        return root;
    }

    //构建最后的结果头
    pub fn build_result_set_info(query_part:&QueryPart)->ResultSetInfo{
        let mut result_info=ResultSetInfo::default();
        if(query_part.return_clause.is_some() || query_part.with_clause.is_some()){
            let project_body=if(query_part.return_clause.is_some()){&query_part.return_clause.as_ref().unwrap().projection_body}else{&query_part.with_clause.as_ref().unwrap().projection_body};
            result_info.distinct=project_body.distinct;
            let ret_items=&project_body.return_items;
            let sort_items=&project_body.sort;
            let skip=&project_body.skip;
            let limit=&project_body.limit;

            //遍历return_items,并根据类型设置result_info的header和colums
            for ret_item in ret_items {
                let expr=&ret_item.expr;
                // println!("expr:{:?}",expr.clone());
                let alias=&ret_item.as_variable;
                let ae=ArithExprNode::new(&expr,&query_part.symbol_table);
                let aggregate=ae.contains_aggregation();
                if (aggregate) {
                    result_info.aggregated=true;   
                }
                let name=expr.to_String();
                let mut _type=SymbolNodeType::Constant;
                if(query_part.symbol_table.symbols.contains_key(&name)){
                    _type=query_part.symbol_table.symbols.get(&name).unwrap()._type.clone();
                }else{
                    if let ExprType::Variable { variable_name } = expr {
                        panic!("Unknown variable: {}" ,name);
                    }
                }
                //设置result info的columns
                match _type {
                    SymbolNodeType::Constant=>{
                        let column=Column::new(name,alias.clone(),aggregate,ResultElementType::Field);
                        result_info.header.columns.push(column);
                    },
                    SymbolNodeType::Parameter=>{
                        let column=Column::new(name,alias.clone(),aggregate,ResultElementType::Field);
                        result_info.header.columns.push(column);
                    },
                    SymbolNodeType::Node=>{
                        let column=Column::new(name,alias.clone(),aggregate,ResultElementType::Node);
                        result_info.header.columns.push(column);
                    },
                    SymbolNodeType::Relationship=>{
                        let column=Column::new(name,alias.clone(),aggregate,ResultElementType::Relationship);
                        result_info.header.columns.push(column);
                    },
                    SymbolNodeType::NamedPath=>{
                        let column=Column::new(name,alias.clone(),aggregate,ResultElementType::Path);
                        result_info.header.columns.push(column);
                    },
                    _=>{
                        panic!("Unknown type: {:?}",_type);
                    }
                }
            }

            result_info.ordered= !sort_items.is_empty();
            result_info.sort_items=sort_items.clone();
            //当expr为整数类型且大于等于0 或 未设置时,skip设置为相应整数
            match skip {
                ExprType::Never()=>{
                    result_info.skip=-1;
                },
                ExprType::IntegerLiteral(arg)=>{
                    if(arg.clone()<0){
                        panic!("expect a positive integer in SKIP: {:?}",arg);
                    }else{
                        result_info.skip=skip.to_Int();
                    }
                },
                _=>{
                    panic!("expect a integer in SKIP: {:?}",skip);
                },
            }
            //当expr为整数类型且大于等于0 或 未设置时,limit设置为相应整数
            match limit {
                ExprType::Never()=>{
                    result_info.limit=-1;
                },
                ExprType::IntegerLiteral(arg)=>{
                    if(arg.clone()<0){
                        panic!("expect a positive integer in LIMIT: {:?}",limit);
                    }else{
                        result_info.limit=limit.to_Int();
                    }
                },
                _=>{
                    panic!("expect a integer in LIMIT: {:?}",limit);
                },
            }
        }else if(query_part.standalone_call_clause.is_some()){
            let procedure_name=query_part.standalone_call_clause.as_ref().unwrap().procedure_name.clone();
            let procedure=global_ptable.get_procedure(&procedure_name);
            if procedure.is_none(){
                // result_info.header.columns.push(Column { name: procedure_name, alias: Default::default(), aggregated: false});
                result_info.header.columns.push(Column { name: procedure_name, alias: Default::default(), aggregated: false, _type: ResultElementType::String });
            }
            else{
                let yield_items=query_part.standalone_call_clause.as_ref().unwrap().yield_items.clone();
                if yield_items.is_empty(){
                    for res in &procedure.unwrap().result{
                        // result_info.header.columns.push(Column{name: res.0.clone(), alias: res.0.clone(), aggregated: false});
                        result_info.header.columns.push(Column{name: res.0.clone(), alias: res.0.clone(), aggregated: false, _type: res.1.1.clone() });
                    }
                }
                else{
                    for yield_item in &yield_items{
                        for res in &procedure.as_ref().unwrap().result{
                            if *yield_item==res.0{
                                // result_info.header.columns.push(Column{name: res.0.clone(), alias: res.0.clone(), aggregated: false});
                                result_info.header.columns.push(Column{name: res.0.clone(), alias: res.0.clone(), aggregated: false, _type: res.1.1.clone() });
                                break;
                            }
                        }
                    }
                }
            }
        }   
        return result_info;
    }

    //构建argument节点
    pub fn build_argument(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        if(query_part.match_clause.is_some()){
            return root;
        }
        let symbol_table=query_part.symbol_table.clone();
        //若符号表中包含argument节点，则根据table创建argument节点
        for symbol in &symbol_table.symbols {
            if(symbol.1.scope == SymbolNodeScope::Argument){
                let argument_op=Rc::new(RefCell::new(OpArgument::new(&symbol_table)));
                return Self::update_stream_root(root, argument_op);
            }
        }
        return root;
    }

    pub fn build_standalone_call_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut call_op=Rc::new(RefCell::new(OpStandaloneCall::new(&query_part)));
        return Self::update_stream_root(root, call_op);
    }

    pub fn build_expand_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        assert!(query_part.match_clause.is_some());
        //start nodes部分 todo:为什么
        let mut pattern_graph=query_part.pattern_graph.clone();
        let mut start_nodes=Vec::<i64>::default();
        for node in &query_part.pattern_graph.nodes{
            if node.borrow().derivation!=Derivation::CREATED && !node.borrow().properties.is_empty(){ 
            // if node.borrow().derivation!=Derivation::CREATED && !node.borrow().properties.is_empty() && node.borrow().properties[0].property_type==PropertyType::Variable{
            //     assert!(pattern_graph.symbol_table.symbols.contains_key(&node.borrow().properties[0].to_string()));
                start_nodes.push(node.borrow().id);
            }
        }
        
        for symbol in &query_part.symbol_table.symbols{
            if symbol.1.scope==SymbolNodeScope::Argument && symbol.1._type==SymbolNodeType::Node{
                if(query_part.pattern_graph.node_map.contains_key(symbol.0)){
                    let id=query_part.pattern_graph.node_map.get(symbol.0).unwrap();
                    start_nodes.push(*id);
                }
            }
        }
        for node in &query_part.pattern_graph.nodes{
            if node.borrow().derivation!=Derivation::CREATED && node.borrow().derivation!=Derivation::MERGED{
                start_nodes.push(node.borrow().id);
            }
        }

        let mut skip_hanging_argument_op=Self::skip_hanging_argument_op(query_part.pattern_graph.clone(), query_part.symbol_table.clone());
        let mut expand_streams=pattern_graph.collect_expand_streams(start_nodes, true);
        let mut traversal_root:Rc<RefCell<dyn Ops>>;
        traversal_root=Rc::new(RefCell::new(OpBase::default()));
        for stream in &expand_streams{
            let mut expand_ops=Vec::<Rc::<RefCell::<dyn Ops>>>::default();
            let mut is_hanging=false;
            for edge in &stream.0{
                let start=pattern_graph.get_node(edge.start_id);
                let relp=pattern_graph.get_relp(edge.relp_id);
                let end=pattern_graph.get_node(edge.end_id);
                if relp.is_none() && end.is_none(){
                    //悬挂点,is_hanging为true
                    assert!(stream.0.len()==1);
                    is_hanging=true;
                    Self::add_scan_op(query_part, pattern_graph.symbol_table.clone(), start.as_ref().unwrap().clone(), &mut expand_ops, skip_hanging_argument_op);
                    if query_part.symbol_table.symbols.contains_key(&start.as_ref().unwrap().borrow().name){
                        if query_part.symbol_table.symbols.get(&start.as_ref().unwrap().borrow().name).unwrap().scope==SymbolNodeScope::Argument{
                            // MATCH (a),(b) WITH a, b多个悬挂点只需一个argument
                            skip_hanging_argument_op=true;
                        }
                    }
                }
                else if relp.as_ref().unwrap().borrow().min_hop>=1 && relp.as_ref().unwrap().borrow().max_hop>=relp.as_ref().unwrap().borrow().min_hop{
                    // println!("min_hop:{},max_hop:{}",relp.as_ref().unwrap().min_hop,relp.as_ref().unwrap().max_hop);

                    expand_ops.push(Rc::new(RefCell::new(OpVarLenExpand::new(&pattern_graph,(start.as_ref().unwrap()).clone(),(end.as_ref().unwrap()).clone(),(relp.as_ref().unwrap()).clone()))));
                }
                else{
                    expand_ops.push(Rc::new(RefCell::new(OpExpandAll::new(&pattern_graph,(start.as_ref().unwrap()).clone(),(end.as_ref().unwrap()).clone(),(relp.as_ref().unwrap()).clone(),&edge.direction))));
                }
                // if end.is_some() && !(end.as_ref().unwrap().borrow().properties.is_empty()){
                //     let property=&end.as_ref().unwrap().borrow().properties[0];
                //     let arith1=ArithOperandNode::set_operand_variadic(end.as_ref().unwrap().borrow().name.clone(), property.field.clone(), &pattern_graph.symbol_table);
                //     let mut arith2=ArithOperandNode::default();
                //     if property.property_type==PropertyType::Parameter{
                //         todo!("not implemented yet");
                //         // arith2=ArithOperandNode::set_operand_constant(PropertyValue::Parameter(property.to_string()));
                //     }
                //     else{
                //         arith2=ArithOperandNode::set_operand_constant(property.value.clone());
                //     }
                //     let filter=RangeFilter{ compare_op: CompareOp::LBR_EQ, arith_expr_left: ArithExprNode::ArithOperandNode(arith1), arith_expr_right: ArithExprNode::ArithOperandNode(arith2) };
                //     let filter_op=Rc::new(RefCell::new(OpFilter::new(Rc::new(RefCell::new(Filter::RangeFilter(filter))))));
                //     expand_ops.push(filter_op);
                // }
            }//end for edge
            if query_part.match_clause.as_ref().is_some() && query_part.match_clause.as_ref().unwrap().is_optional && !expand_ops.is_empty(){
                expand_ops.push(Rc::new(RefCell::new(OpOptional::new())));
            }
            expand_ops.reverse();
            if !is_hanging{
                assert!(!stream.0.is_empty());
                let mut scan_ops=Vec::<Rc::<RefCell::<dyn Ops>>>::default();
                let start_node=pattern_graph.get_node(stream.0[0].start_id).unwrap();
                Self::add_scan_op(query_part, pattern_graph.symbol_table.clone(), start_node.clone(), &mut scan_ops, false);
                scan_ops.reverse();
                for scan_op in scan_ops{
                    expand_ops.push(scan_op);
                }
            }

            if Self::single_branch_connect(&mut expand_ops).is_none(){continue;}
            if traversal_root.borrow_mut().get_type()==OpType::Never{
                traversal_root=expand_ops[0].clone();
            }
            else{
                if traversal_root.borrow_mut().get_type()==OpType::CartesianProduct{
                    traversal_root.borrow_mut().add_child(traversal_root.clone(), expand_ops[0].clone());
                }
                else{
                    let mut cartesian_op=Rc::new(RefCell::new(OpCartesianProduct::new()));
                    cartesian_op.borrow_mut().add_child(cartesian_op.clone(), traversal_root.clone());
                    cartesian_op.borrow_mut().add_child(cartesian_op.clone(), expand_ops[0].clone());
                    traversal_root=cartesian_op;
                }
            }
        }//end for stream
        if traversal_root.borrow_mut().get_type()==OpType::Never{
            //判断有无argument
            let has_argument=Self::has_argument(pattern_graph.symbol_table.clone());
            if !has_argument{todo!("not implemented yet");}
            //判断是否均为悬挂点
            for stream in &expand_streams{
                if stream.0.len()!=1 ||pattern_graph.get_relp(stream.0[0].relp_id).is_some(){
                    todo!("not implemented yet");
                }
            }
            traversal_root=Rc::new(RefCell::new(OpArgument::new(&pattern_graph.symbol_table)));
        }
        // 调整树结构，使得笛卡尔积下的argument放到scan下
        // 删掉笛卡尔积，将第二个孩子作为根节点,并且更改scan为dynamic
        // 目前只处理笛卡尔积只有两个孩子的情况
        // 例如：
        // 处理前:
        // Cartesian Product
        //         Argument [c,f]
        //         Expand(All) [film <-- p]
        //             Expand(All) [m --> film]
        //                 Node By Label Scan [m:Person]
        //  处理后:
        //  Expand(All) [film <-- p]
        //         Expand(All) [m --> film]
        //             Node By Label Scan Dynamic [m:Person]
        //                 Argument [c,f]
        if !(traversal_root.borrow().get_type()==OpType::Never){
            if traversal_root.borrow().get_type()==OpType::CartesianProduct
                && traversal_root.borrow().get_children()[0].get_type()==OpType::Argument{
                    if traversal_root.borrow().get_children().len()!=2{todo!("not implemented more than two cartesian product yet");}
                    let child0=traversal_root.borrow_mut().get_children()[0].clone();
                    let child1=traversal_root.borrow_mut().get_children()[1].clone();
                    traversal_root.borrow_mut().remove_child(child0.clone());
                    traversal_root.borrow_mut().remove_child(child1.clone());
                    traversal_root=child1;
                }
        }
        if !root.is_empty(){
            if root.get_type()!=OpType::Unwind && root.get_type()!=OpType::Argument{todo!("not implemented yet");}
            if traversal_root.borrow_mut().get_type()==OpType::CartesianProduct{
                let mut taps=Vec::<Rc::<RefCell<dyn Ops>>>::default();
                taps=Self::stream_taps(traversal_root.clone(), taps);
                for mut tap in taps{
                    if tap.is_scan(){continue;}
                    if !tap.is_dynamic_scan(){todo!("not implemented yet");}
                    tap.add_child(root.clone());
                    return traversal_root;
                }
            }
            else{
                let tap=Self::locate_tap(traversal_root.clone());
                if tap.is_some(){
                    if tap.as_ref().unwrap().is_scan(){
                        let mut cartesian=Rc::new(RefCell::new(OpCartesianProduct::new()));
                        cartesian.borrow_mut().add_child(cartesian.clone(), traversal_root.clone());
                        cartesian.borrow_mut().add_child(cartesian.clone(), root.clone());
                        return cartesian;
                    }
                    else{
                        if !(tap.as_ref().unwrap().is_dynamic_scan()){todo!("not implemented yet");}
                        return Self::update_stream_root(root.clone(), traversal_root.clone());
                    }
                }
            }
            traversal_root.borrow_mut().add_child(traversal_root.clone(), root.clone());
        }
        // println!("traver root:{}",traversal_root.dump_tree(String::default(), 0));
        return traversal_root;
    }

    pub fn build_unwind_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let arith_expr_node=ArithExprNode::new(&query_part.unwind_clause.as_ref().unwrap().expression, &query_part.symbol_table);
        let mut unwind_op=Rc::new(RefCell::new(OpUnwind::new(&arith_expr_node,&query_part.unwind_clause.as_ref().unwrap().variable,&query_part.symbol_table)));
        //若符号表中包含unwind子句的符号，并且作用域为DerivedArgument，则新建Argument节点。
        // if(query_part.symbol_table.symbols.contains_key(&query_part.unwind_clause.as_ref().unwrap().variable))
        //     && (query_part.symbol_table.symbols.get(&query_part.unwind_clause.as_ref().unwrap().variable).unwrap().scope==SymbolNodeScope::DerivedArgument){
        //         let argument_op=Rc::new(RefCell::new(OpArgument::new(&query_part.symbol_table)));
        //         //todo
        //         unwind_op.borrow_mut().add_child(unwind_op.clone(),argument_op.clone());
        //         // argument_op.borrow_mut().set_parent(unwind_op);
        // }
        return Self::update_stream_root(root, unwind_op);
    }

    pub fn build_inquery_call_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut call_op=Rc::new(RefCell::new(OpInqueryCall::new(&query_part,&query_part.pattern_graph)));
        return Self::update_stream_root(root, call_op);
    }

    pub fn build_create_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let create=Rc::new(RefCell::new(OpCreate::new(query_part,&query_part.pattern_graph)));
        return Self::update_stream_root(root, create);
    }

    pub fn build_merge_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut merge_op=Rc::new(RefCell::new(OpMerge::new(&query_part,&query_part.pattern_graph)));
        return Self::update_stream_root(root, merge_op);
    }

    pub fn build_delete_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut delete_op=Rc::new(RefCell::new(OpDelete::new(query_part,&query_part.pattern_graph)));
        return Self::update_stream_root(root, delete_op);
    }

    pub fn build_set_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let set=Rc::new(RefCell::new(OpSet::new(&query_part,&query_part.pattern_graph)));
        return Self::update_stream_root(root, set);
    }

    pub fn build_remove_op(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut remove_op=Rc::new(RefCell::new(OpRemove::new(&query_part,&query_part.pattern_graph)));
        return Self::update_stream_root(root, remove_op);
    }

    pub fn build_return_op(&self,query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut ops:Vec<Rc<RefCell<dyn Ops>>>=Default::default();
        let result_op=Rc::new(RefCell::new(OpProduceResults::new()));
        ops.push(result_op);
        //依次添加相关节点
        if(self.result_info.limit>=0){
            let limit_op=Rc::new(RefCell::new(OpLimit::new(self.result_info.limit)));
            ops.push(limit_op);
        }
        if(self.result_info.skip>=0){
            let skip_op=Rc::new(RefCell::new(OpSkip::new(self.result_info.skip)));
            ops.push(skip_op);
        }
        if(self.result_info.ordered){
            let sort_op=Rc::new(RefCell::new(OpSort::new(&(self.result_info.sort_items),self.result_info.skip,self.result_info.limit,&query_part.symbol_table)));
            ops.push(sort_op);
        }
        if(self.result_info.distinct){
            let distinct_op=Rc::new(RefCell::new(OpDistinct::new()));
            ops.push(distinct_op);
        }
        if(self.result_info.aggregated){
            let aggregated_op=Rc::new(RefCell::new(OpAggregate::new(query_part,&query_part.symbol_table,&self.result_info.header)));
            ops.push(aggregated_op);
        }else{
            let project_op=Rc::new(RefCell::new(OpProject::new(query_part,&query_part.symbol_table)));
            ops.push(project_op);
        }
        let new_root=Self::single_branch_connect(&mut ops);
        return Self::update_stream_root(root, new_root.unwrap());
    }

    pub fn build_with_op(&self,query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let mut ops:Vec<Rc<RefCell<dyn Ops>>>=Default::default();
        //依次添加相关节点
        if(self.result_info.limit>=0){
            let limit_op=Rc::new(RefCell::new(OpLimit::new(self.result_info.limit)));
            ops.push(limit_op);
        }
        if(self.result_info.skip>=0){
            let skip_op=Rc::new(RefCell::new(OpSkip::new(self.result_info.skip)));
            ops.push(skip_op);
        }
        if(self.result_info.ordered){
            let sort_op=Rc::new(RefCell::new(OpSort::new(&(self.result_info.sort_items),self.result_info.skip,self.result_info.limit,&query_part.symbol_table)));
            ops.push(sort_op);
        }
        if(self.result_info.distinct){
            let distinct_op=Rc::new(RefCell::new(OpDistinct::new()));
            ops.push(distinct_op);
        }
        if(self.result_info.aggregated){
            let aggregated_op=Rc::new(RefCell::new(OpAggregate::new(query_part,&query_part.symbol_table,&self.result_info.header)));
            ops.push(aggregated_op);
        }else{
            let project_op=Rc::new(RefCell::new(OpProject::new(query_part,&query_part.symbol_table)));
            ops.push(project_op);
        }
        let new_root=Self::single_branch_connect(&mut ops);
        return Self::update_stream_root(root, new_root.unwrap());
    }

    //对某个子句构建op tree
    pub fn build_clause(&self,clause:&Clause,query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        match clause{
            Clause::MatchClause(_) => {root=Self::build_expand_op(query_part, root.clone());},
            Clause::ReturnClause(_) => {root=self.build_return_op(query_part, root.clone());},
            Clause::WithClause(_) => {root=self.build_with_op(query_part, root.clone());},
            Clause::UnwindClause(_) => {root=Self::build_unwind_op(query_part, root.clone());},
            Clause::CreateClause(_) => {
                if Self::find_op_type(root.clone(), OpType::Create).is_empty(){
                    root=Self::build_create_op(query_part, root.clone());
                }
            },
            Clause::SetClause(_) => {
                if Self::find_op_type(root.clone(), OpType::Set).is_empty(){
                    root=Self::build_set_op(query_part, root.clone());
                }
            },
            Clause::DeleteClause(_) => {
                if Self::find_op_type(root.clone(), OpType::Delete).is_empty(){
                    root=Self::build_delete_op(query_part, root.clone());
                }
            },
            Clause::RemoveClause(_) => {
                if Self::find_op_type(root.clone(), OpType::Remove).is_empty(){
                    root=Self::build_remove_op(query_part, root.clone());
                }
            },
            Clause::MergeClause(_) => {
                if Self::find_op_type(root.clone(), OpType::Merge).is_empty(){
                    root=Self::build_merge_op(query_part, root.clone());
                }
            },
            Clause::InqueryCallClause(_) => {root=Self::build_inquery_call_op(query_part, root.clone());},
            Clause::StandaloneCallClause(_) => {root=Self::build_standalone_call_op(query_part, root.clone());},
            Clause::Never => todo!("not implemented yet"),
        }
        //当clause为最后一个，并且当前part没有with子句、return子句时，构建OpProduceResults
        //return子句本身会构建OpProduceResults，with子句不需要
        //对于"match (b) set b.age=2;"需要额外构建
        if query_part.clauses[query_part.clauses.len()-1]==*clause{
            if query_part.return_clause.is_none() && query_part.with_clause.is_none(){
                let mut produce_results=Rc::new(RefCell::new(OpProduceResults::new()));
                root=Self::update_stream_root(root.clone(), produce_results);
            }
        }
        // println!("build clause root:{}",root.dump_plan(String::default(), 0));
        return root;
    }

    //获取以node为根的整棵树的modifies
    pub fn get_modifies_for_node(node:Rc<RefCell<dyn Ops>>)->Vec<String>{
        let mut modifies=Vec::<String>::default();
        if !node.get_modifies().is_empty(){
            modifies=node.get_modifies();
        }
        let mut re_children=node.get_children();
        re_children.reverse();
        for child in re_children{
            let child_modifies=Self::get_modifies_for_node(child.clone());
            for s in child_modifies{
                modifies.push(s.clone());
            }
        }
        return modifies;
    }
    pub fn place_filter_to_node(filter:Rc<RefCell<Filter>>,mut node:&mut Rc<RefCell<dyn Ops>>)->bool{
        if node.is_empty() && !(filter.borrow_mut().is_empty()){return false;}
        let mut re_children=node.get_children();
        re_children.reverse();
        for child in re_children{
            //判断child的modifies是否包含f其中一个alias
            let mut contain_modifies=false;
            for alias in filter.borrow_mut().alias(){
                if child.get_modifies().contains(&alias){
                    contain_modifies=true;
                    break;
                }
            }

            //确认child为根的子树是否包含filter的全部alias
            let modifies=Self::get_modifies_for_node(child.clone());
            let mut all_modifies=true;
            for alias in filter.borrow_mut().alias(){
                if !modifies.contains(&alias){
                    all_modifies=false;
                    break;
                }
            }
            //println!("execution plan:{:?},{:?},{:?}",child.get_modifies(),contain_modifies,all_modifies);
            //如果child本身包含filter中至少一个变量且child为根的子树包含filter全部变量,这说明child
            //那就从child往上找到孩子个数为1的算子(个数大于1的apply,cartesian)
            if contain_modifies&&all_modifies{
                let op_filter=Rc::new(RefCell::new(OpFilter::new(filter.clone())));
                let mut current=child.get_parent().clone();
                let mut insert=child.get_parent().clone();
                while current.is_some(){
                    if current.as_ref().unwrap().get_children().len()== 1{
                        insert=current.clone();
                        break;
                    }
                    current=current.unwrap().get_parent().clone();
                }
                insert.unwrap().push_in_between(op_filter);
                return true;
            }
            else{
                if Self::place_filter_to_node(filter.clone(), &mut child.clone()){
                    return true;
                }
            }
        }
        return false;
    }
    pub fn place_filter(filter:&Filter,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        let rr_filter=Rc::new(RefCell::new(filter.clone()));
        if filter.is_empty(){return root;}
        //alias为空,推到离叶子节点越近越好
        if filter.alias().is_empty(){
            let mut leaf=root.clone();
            while !leaf.get_children().is_empty(){
                leaf=leaf.get_children()[0].clone();
            }
            let mut filter_op=Rc::new(RefCell::new(OpFilter::new(rr_filter.clone())));
            if leaf.get_parent().is_some(){
                let mut parent=leaf.get_parent().unwrap().clone();
                parent.push_in_between(filter_op.clone());
            }
            else{
                filter_op.borrow_mut().add_child(filter_op.clone(), leaf.clone());
                return filter_op;
            }
            // println!("filter:{}",filter_op.borrow_mut().dump_tree(String::default(), 0));
        }
        else{
            //这里其实是filter放置的小优化:对于and连接的filter,可以直接短路,分别放置filter
            if filter.get_type()==FilterType::BINARY && filter.to_binary().logical_op==LogicalOp::LBR_AND{
                root=Self::place_filter(&filter.to_binary().left, root.clone());
                root=Self::place_filter(&filter.to_binary().right, root.clone());
            }
            else{
                if !Self::place_filter_to_node(rr_filter.clone(), &mut root){
                    if filter.contain_alias(root.get_modifies()){
                        let mut op_filter=Rc::new(RefCell::new(OpFilter::new(rr_filter.clone())));
                        op_filter.borrow_mut().add_child(op_filter.clone(), root.clone());
                        root=op_filter;
                    }
                    else{
                        panic!("ignored filter: {:?}",filter.clone());
                    }
                }
            }
        }
        //println!("execution plan root:{}",root.dump_tree(String::default(), 0));
        return root;
    }

    //对于两个连续的filter,且父filter只有一个孩子,则合并
    pub fn merge_filter(mut root:&mut Rc<RefCell<dyn Ops>>){
        if root.is_empty(){return;}
        if root.get_type()==OpType::Filter && root.get_children().len()==1
            && root.get_children()[0].get_type()==OpType::Filter{
                let filter=root.borrow_mut().as_any().downcast_mut::<OpFilter>().unwrap().filter.clone();
                let child_filter=root.get_children()[0].borrow_mut().as_any().downcast_mut::<OpFilter>().unwrap().filter.clone();
                let merge_filter=Filter::Binary(Box::new(filter.borrow_mut().clone()), Box::new(child_filter.borrow_mut().clone()), LogicalOp::LBR_AND);
                let mut op_filter=Rc::new(RefCell::new(OpFilter::new(Rc::new(RefCell::new(merge_filter.clone())))));
                for child in root.get_children()[0].get_children(){
                    op_filter.borrow_mut().add_child(op_filter.clone(), child.clone());
                }
                if root.get_parent().is_some(){
                    root.get_parent().unwrap().add_child(op_filter.clone());
                    root.get_parent().unwrap().remove_child(root.clone());
                }
                else{
                    op_filter.borrow_mut().remove_parent();
                }
                *root=op_filter;
                Self::merge_filter(&mut root);
            }
        else{
            for child in &mut root.get_children(){
                Self::merge_filter(child);
            }
        }
    }

    //放置filter节点,只有match和with子句中有where表达式
    pub fn place_filter_ops(query_part:&QueryPart,mut root:Rc<RefCell<dyn Ops>>)->Rc<RefCell<dyn Ops>>{
        //println!("grandson:{}",root.get_children()[0].get_children()[0].get_parent().unwrap().dump_tree(String::default(), 0));
        if query_part.match_clause.is_some(){
            let where_expr=&query_part.match_clause.as_ref().unwrap().where_expr;
            if where_expr.get_type()==ExprTypeName::Filter{
                root=Self::place_filter(&where_expr.to_filter(), root.clone());
                // println!("root:{}",root.dump_tree(String::default(), 0));
                Self::merge_filter(&mut root);
            }
        }
        if query_part.with_clause.is_some(){
            let where_expr=&query_part.with_clause.as_ref().unwrap().where_expr;
            if where_expr.get_type()==ExprTypeName::Filter{
                root=Self::place_filter(&where_expr.to_filter(), root.clone());
                Self::merge_filter(&mut root);
            }
        }
        return root;
    }

    //构建single_query中的一个part
    pub fn build_query_part(&mut self,query_part:&QueryPart)->Rc<RefCell<dyn Ops>>{
        let root=Rc::new(RefCell::new(OpBase::default()));
        self.result_info=Self::build_result_set_info(query_part);
        let mut root=Self::build_argument(query_part, root.clone());
        for clause in &query_part.clauses{
            root=self.build_clause(clause, query_part,root.clone());
        }
        root=Self::place_filter_ops(query_part, root.clone());
        return root;
    }

    //构建single query
    pub fn build_sglquery(&mut self,sgl_query:&SingleQuery)->Rc<RefCell<dyn Ops>>{
        let mut sgl_root=self.build_query_part(&sgl_query.query_parts[0]);
        for i in 1..sgl_query.query_parts.len(){
            let part_root=self.build_query_part(&sgl_query.query_parts[i]);
            sgl_root=Self::realign_alias_id(sgl_root.clone(),&sgl_query.query_parts[i].symbol_table);
            sgl_root=Self::connect(sgl_root.clone(), part_root,&sgl_query.query_parts[i].pattern_graph);
        }
        return sgl_root;
    }

    //构建regular query
    pub fn build(&mut self,regular_query:&RegularQuery){
        if(!Self::check_union_return(regular_query)){
            panic!("every query in an union should have the same return columns");
        }
        
        //第一个single query构建的操作树的根
        let mut root=self.build_sglquery(&(&regular_query.single_querys)[0]);
        //将其余single query构建的操作树挂载到root下
        for i in 1..regular_query.single_querys.len(){
            let sgl_root=self.build_sglquery(&(&regular_query.single_querys)[i]);
            let mut op_union=root.get_children()[0].clone();
            //若不是union类型节点，则新建一个union节点，插入到操作树中
            if op_union.get_type()!=OpType::Union{
                op_union=Rc::new(RefCell::new(OpUnion::new()));
                root.push_in_between(op_union.clone());
            }
            //将single query的孩子添加到union节点下
            for child in sgl_root.get_children(){
                op_union.add_child(child.clone());
            }
        }
        self.root=Some(root.clone());
        self.pass_manager();
        println!("plan:\n{}",root.dump_tree(String::default(), 1));
    }

    pub fn execute(&mut self,runtime_context:&mut RuntimeContext){
        if let Some(real_root)=&mut self.root{
            let res=real_root.clone().initialize(runtime_context);
            if res==OpResult::Consuming{
                let mut res=real_root.clone().consume(runtime_context);
                while res==OpResult::Consuming{
                    res=real_root.clone().consume(runtime_context);
                }
            }
        }
    }
}
 