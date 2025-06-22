use std::collections::HashSet;
use std::fmt::Debug;
use std::ptr;
use dyn_clone::DynClone;
use eq_float::F64;


use crate::typedef::{pattern_graph::PropertyValue,ExprType,RecordEntryType,runtime_context,Entry,RuntimeContext,Record,Filter,symbol_table::*};
use super::{arith_function::*, AggregateFunction, MaxFunc, MinFunc, SumFunc,AvgFunc,CountFunc,CollectFunc,PercentilecontFunc,PercentilediscFunc,StdevFunc,StdevpFunc,VarianceFunc,VariancepFunc};
#[derive(Clone,PartialEq,Eq)]
pub enum ArithExprNode{
    ArithOperandNode(ArithOperandNode),//操作数,运算对象
    ArithOpNode(ArithOpNode),//操作符
    Never,
}

impl Default for ArithExprNode{
    fn default() -> Self { ArithExprNode::Never }
}

impl Debug for ArithExprNode{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArithExprNode::ArithOperandNode(operand) => {write!(f,"{:?}",operand);},
            ArithExprNode::ArithOpNode(op) => {write!(f,"{:?}",op);},
            ArithExprNode::Never => {write!(f,"ArithExprNode Never");},
        }
        return Ok(());
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ArithOperandType{
    Constant,
    Parameter,
    Variadic,
    Never,
}



impl Default for ArithOperandType{
    fn default() -> Self { ArithOperandType::Never }
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ArithOperandConstant{
    pub constant:PropertyValue,
}
//包含变量名和属性名
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ArithOperandVariadic{
    pub name:String,
    pub name_symbol_id:usize,//name对应变量在symbol_table里的id
    pub prop_name:String,
}
//包含参数名
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ArithOperandParameter{
    pub name:String,
    pub name_symbol_id:usize,//name对应参数在symbol_table里的id
}
//操作数节点包括常量、变量、参数类型
#[derive(Clone,PartialEq,Eq)]
pub enum ArithOperandNode{
    Constant(ArithOperandConstant),
    Variadic(ArithOperandVariadic),
    Parameter(ArithOperandParameter),
    Never,
}

impl Default for ArithOperandNode{
    fn default() -> Self {
        ArithOperandNode::Never
    }
}

impl Debug for ArithOperandNode{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Constant(arg0) => {
                writeln!(f,"\n              Operand Constant:");
                writeln!(f,"                constant:{:?}",arg0.constant);
            },
            Self::Variadic(arg0) => {
                writeln!(f,"\n              Operand Variadic:");
                writeln!(f,"                name:{:?}",arg0.name);
                writeln!(f,"                name_symbol_id:{:?}",arg0.name_symbol_id);
                writeln!(f,"                prop_name:{:?}",arg0.prop_name);
            },
            Self::Parameter(arg0) => {
                writeln!(f,"\n              Operand Parameter:");
                writeln!(f,"                name:{:?}",arg0.name);
                writeln!(f,"                name_symbol_id:{:?}",arg0.name_symbol_id);
            },
            Self::Never => {writeln!(f, "Operand Never");},
        }
        return Ok(());
    }
}


//返回所有函数名称
fn return_all_funcs()->Vec<String>{
    let mut funcs=Vec::<String>::default();
    funcs.push("id".to_string());
    funcs.push("euid".to_string());
    funcs.push("endnode".to_string());
    funcs.push("startnode".to_string());
    funcs.push("properties".to_string());
    funcs.push("head".to_string());
    funcs.push("last".to_string());
    funcs.push("size".to_string());
    funcs.push("length".to_string());
    funcs.push("labels".to_string());
    funcs.push("propkeys".to_string());
    funcs.push("range".to_string());
    funcs.push("subscript".to_string());
    funcs.push("abs".to_string());
    funcs.push("ceil".to_string());
    funcs.push("floor".to_string());
    funcs.push("rand".to_string());
    funcs.push("round".to_string());
    funcs.push("sign".to_string());
    funcs.push("toboolean".to_string());
    funcs.push("tofloat".to_string());
    funcs.push("tostring".to_string());
    funcs.push("tointeger".to_string());
    funcs.push("datetime".to_string());
    funcs.push("datetimecomponent".to_string());
    funcs.push("bin".to_string());
    funcs.push("coalesce".to_string());
    // funcs.push("native.getedgefield".to_string());
    funcs.push("topath".to_string());
    funcs.push("tolist".to_string());
    funcs.push("tolistcomprehension".to_string());
    return funcs;
}
//返回所有聚集函数名称
fn return_all_agg_funcs()->Vec<String>{
    let mut agg_funcs=Vec::<String>::default();
    agg_funcs.push("sum".to_string());
    agg_funcs.push("avg".to_string());
    agg_funcs.push("max".to_string());
    agg_funcs.push("min".to_string());
    agg_funcs.push("count".to_string());
    agg_funcs.push("collect".to_string());
    agg_funcs.push("percentilecont".to_string());
    agg_funcs.push("percentiledisc".to_string());
    agg_funcs.push("stdev".to_string());
    agg_funcs.push("stdevp".to_string());
    agg_funcs.push("variance".to_string());
    agg_funcs.push("variancep".to_string());
    return agg_funcs;
}

//根据函数名称查找是否为函数
fn find_func(func_name:&String)->usize{
    //0表示找不到,1表示普通func,2表示Aggfunc
    let funcs=return_all_funcs();
    let agg_funcs=return_all_agg_funcs();
    let name=func_name.to_ascii_lowercase();
    if funcs.contains(&name){return 1;}
    else if agg_funcs.contains(&name){return 2;}
    else {return 0;}
}

#[derive(Default,Clone)]
pub struct ArithOpFunc{
    pub name:String,
    pub func:Option<fn(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry>,
    pub children:Box<Vec<ArithExprNode>>
}

impl Debug for ArithOpFunc{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArithOpFunc").field("name", &self.name).field("children", &self.children).finish()
    }
}
impl PartialEq for ArithOpFunc{
    fn eq(&self, other: &Self) -> bool {
        return ptr::eq(self,other);
    }
}

impl Eq for ArithOpFunc{}

impl ArithOpFunc{
    fn set_func(&mut self,func_name:&String){
        self.name=func_name.to_string().to_ascii_lowercase();
        match &self.name[..]{
            "id"=>{self.func=Some(id);}
            "euid"=>{self.func=Some(euid);}
            "endnode"=>{self.func=Some(end_node);}
            "startnode"=>{self.func=Some(start_node);}
            "properties"=>{self.func=Some(properties);}
            "head"=>{self.func=Some(head);}
            "last"=>{self.func=Some(last);}
            "size"=>{self.func=Some(size);}
            "length"=>{self.func=Some(length);}
            "labels"=>{self.func=Some(labels);}
            "propkeys"=>{self.func=Some(prop_keys);}
            "range"=>{self.func=Some(range);}
            "subscript"=>{self.func=Some(subscript);}
            "abs"=>{self.func=Some(abs);}
            "ceil"=>{self.func=Some(ceil);}
            "floor"=>{self.func=Some(floor);}
            "rand"=>{self.func=Some(rand);}
            "round"=>{self.func=Some(round);}
            "sign"=>{self.func=Some(sign);}
            "toboolean"=>{self.func=Some(to_boolean);}
            "tofloat"=>{self.func=Some(to_float);}
            "tostring"=>{self.func=Some(to_string);}
            "tointeger"=>{self.func=Some(to_integer);}
            "datetime"=>{self.func=Some(datetime);}
            "datetimecomponent"=>{self.func=Some(datetimecomponent);}
            "bin"=>{self.func=Some(bin);}
            "coalesce"=>{self.func=Some(coalesce);}
            // "native.getedgefield"=>{self.func=Some(native_get_edge_field);}
            "topath"=>{self.func=Some(to_path);}
            "tolist"=>{self.func=Some(to_list);}
            "tolistcomprehension"=>{self.func=Some(to_list_comprehension);}
            _=>{todo!("not implemented yet")}
        }
    }
}//先在普通func里找,找不到在AggFunc里找

pub struct ArithOpAggFunc{
    pub name:String,
    pub agg_function:Box<dyn AggregateFunction>,
    pub result:Entry,
    pub children:Box<Vec<ArithExprNode>>
}
impl Default for ArithOpAggFunc{
    fn default() -> Self {
        Self { name: Default::default(), agg_function: Box::new(MaxFunc::default()), children: Default::default(), result: Default::default() }
    }
}
impl Debug for ArithOpAggFunc{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f,"name:{}",self.name);
        writeln!(f,"children:{:?}",self.children);
        return Ok(());
    }
}
impl Clone for ArithOpAggFunc{
    fn clone(&self) -> Self {
        Self { name: self.name.clone(), agg_function: self.agg_function.clone(), children: self.children.clone(), result: self.result.clone() }
    }
}
impl PartialEq for ArithOpAggFunc{
    fn eq(&self, other: &Self) -> bool {
        return ptr::eq(self, other);
    }
}
impl Eq for ArithOpAggFunc{}
impl ArithOpAggFunc{
    fn set_func(&mut self,func_name:&String){
        self.name=func_name.to_string().to_ascii_lowercase();
        match &self.name[..]{
            "sum"=>{self.agg_function=Box::new(SumFunc::default());},
            "avg"=>{self.agg_function=Box::new(AvgFunc::default());},
            "max"=>{self.agg_function=Box::new(MaxFunc::default());},
            "min"=>{self.agg_function=Box::new(MinFunc::default());},
            "count"=>{self.agg_function=Box::new(CountFunc::default());},
            "collect"=>{self.agg_function=Box::new(CollectFunc::default());},
            "percentilecont"=>{self.agg_function=Box::new(PercentilecontFunc::default());},
            "percentiledisc"=>{self.agg_function=Box::new(PercentilediscFunc::default());},
            "stdev"=>{self.agg_function=Box::new(StdevFunc::default());},
            "stdevp"=>{self.agg_function=Box::new(StdevpFunc::default());},
            "variance"=>{self.agg_function=Box::new(VarianceFunc::default());},
            "variancep"=>{self.agg_function=Box::new(VariancepFunc::default());},
            _=>{todo!("not implemented yet")}
        }
    }
}


#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ArithOpFilter{
    pub filter:Box<Filter>,
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ArithOpCase{
    pub children:Box<Vec<ArithExprNode>>
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct ArithOpMath{
    pub children:Box<Vec<ArithExprNode>>
}

//运算符节点包括函数运算、聚集函数运算、过滤器、数学运算...
#[derive(Clone,PartialEq,Eq)]
pub enum ArithOpNode{
    Function(ArithOpFunc),
    AggFunction(ArithOpAggFunc),
    Filter(ArithOpFilter),
    Case(ArithOpCase),
    Math(ArithOpMath),
    Never,
}

impl Default for ArithOpNode{
    fn default() -> Self {
        ArithOpNode::Never
    }
}

impl Debug for ArithOpNode{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Function(arg0) => {
                writeln!(f,"\n              OpFunc:");
                writeln!(f,"                function_name:{}",arg0.name);
                writeln!(f,"                children:");
                for child in &*arg0.children{
                    write!(f,"                  {:?}",child);
                }
            },
            Self::AggFunction(arg0) => {
                writeln!(f,"\n              OpAggFunc:");
                writeln!(f,"                agg_function_name:{}",arg0.name);
                writeln!(f,"                children:");
                for child in &*arg0.children{
                    write!(f,"                  {:?}",child);
                }
            },
            Self::Filter(arg0) => {
                writeln!(f,"\n              OpFilter:");
                writeln!(f,"                filter:{:?}",arg0.filter);
            },
            Self::Case(arg0) => {
                writeln!(f,"\n              OpCase:");
                writeln!(f,"                children:");
                for child in &*arg0.children{
                    write!(f,"                  {:?}",child);
                }
            },
            Self::Math(arg0) => {
                writeln!(f,"\n              OpMath:");
                writeln!(f,"                children:");
                for child in &*arg0.children{
                    write!(f,"                  {:?}",child);
                }
            },
            Self::Never => {writeln!(f, "OpNever");},
        }
        return Ok(());
    }
}

impl ArithOpNode{
    pub fn to_string(&self)->String{
        let mut res=String::default();
        match self{
            ArithOpNode::Function(arg) => {
                res.push_str(&arg.name);
                res.push_str("(");
                for child in &*arg.children{
                    res.push_str(&child.to_string());
                    res.push_str(",");
                }
                if arg.children.len()>0{res.pop();}
                res.push_str(")");
            },
            ArithOpNode::AggFunction(arg) => {
                res.push_str(&arg.name);
                res.push_str("(");
                for child in &*arg.children{
                    res.push_str(&child.to_string());
                    res.push_str(",");
                }
                if arg.children.len()>0{res.pop();}
                res.push_str(")");
            },
            ArithOpNode::Filter(arg) => {
                res.push_str("(");
                res.push_str(")");
            },
            ArithOpNode::Case(arg) => {
                res.push_str("(");
                for child in &*arg.children{
                    res.push_str(&child.to_string());
                    res.push_str(",");
                }
                if arg.children.len()>0{res.pop();}
                res.push_str(")");
            },
            ArithOpNode::Math(arg) => {
                res.push_str("(");
                for child in &*arg.children{
                    res.push_str(&child.to_string());
                    res.push_str(",");
                }
                if arg.children.len()>0{res.pop();}
                res.push_str(")");
            },
            ArithOpNode::Never => todo!(),
            
        }
        return res;
    }
    pub fn is_func(&self)->bool{
        if let ArithOpNode::Function(_)=self{
            return true;
        }
        else{return false;}
    }
    pub fn to_func(&self)->&ArithOpFunc{
        if let ArithOpNode::Function(arg)=self{
            return arg;
        }
        panic!("not func")
    }
    pub fn to_math(&self)->&ArithOpMath{
        if let ArithOpNode::Math(arg)=self{
            return arg;
        }
        panic!("not math")
    }

    pub fn realign_alias_id(&mut self,symbol_table:&SymbolTable){
        match self{
            ArithOpNode::Function(arg) => {
                for child in &mut *arg.children{
                    child.realign_alias_id(symbol_table);
                }
            },
            ArithOpNode::AggFunction(arg) => {
                for child in &mut *arg.children{
                    child.realign_alias_id(symbol_table);
                }
            },
            ArithOpNode::Filter(_) => {return},
            ArithOpNode::Case(arg) => {
                for child in &mut *arg.children{
                    child.realign_alias_id(symbol_table);
                }
            },
            ArithOpNode::Math(arg) => {
                for child in &mut *arg.children{
                    child.realign_alias_id(symbol_table);
                }
            },
            ArithOpNode::Never => todo!(),
        }
    }

    pub fn evaluate(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->Entry{
        match self{
            ArithOpNode::Function(arg) => {
                let output=Entry::default();
                if arg.func.is_some(){
                    return arg.func.unwrap()(runtime_context,record,&mut arg.children);
                }
                return output;
            },
            ArithOpNode::AggFunction(arg) => return arg.result.clone(),
            ArithOpNode::Filter(arg) => {
                return Entry::Constant(PropertyValue::Bool(arg.filter.do_filter(runtime_context, record)));
            },
            ArithOpNode::Case(_) => todo!(),
            ArithOpNode::Math(arg) => {
                let mut stack=Vec::<PropertyValue>::default();
                for child in &mut *arg.children{
                    if !child.is_math_operator(){
                        let value=child.evaluate(runtime_context, record);
                        stack.push(value.to_constant().clone());
                    }
                    else{
                        assert!(!stack.is_empty());
                        let right=stack.last().unwrap().clone();
                        stack.pop();
                        assert!(!stack.is_empty());
                        let left=stack.last().unwrap().clone();
                        stack.pop();
                        let operand=child.to_operand().to_constant().constant.to_string();
                        let mut res=PropertyValue::default();
                        match operand.as_str(){
                            "+"=>{
                                res=add(&left,&right);
                            },
                            "-"=>{
                                res=sub(&left,&right);
                            },
                            "*"=>{
                                res=mul(&left,&right);
                            },
                            "/"=>{
                                res=div(&left,&right);
                            },
                            "%"=>{
                                res=mod_(&left,&right);
                            },
                            "^"=>{
                                res=pow(&left,&right);
                            },
                            _=>panic!("not possible")
                        }
                        stack.push(res);
                    }
                }
                assert!(!stack.is_empty());
                return Entry::Constant(stack.last().unwrap().clone())
            },
            ArithOpNode::Never => todo!(),
        }
    }
}


impl ArithOperandNode{
    pub fn to_string(&self)->String{
        let mut res=String::default();
        match self{
            ArithOperandNode::Constant(arg) => {
                res.push_str(&arg.constant.print_to_string());
            },
            ArithOperandNode::Variadic(arg) => {
                res.push_str(&arg.name);
                if !arg.prop_name.is_empty(){
                    res.push_str(".");
                    res.push_str(&arg.prop_name);
                }
            },
            ArithOperandNode::Parameter(arg) => {
                res.push_str(&arg.name);
            },
            ArithOperandNode::Never => {},
        }
        return res;
    }
    pub fn new(expr:&ExprType,symbol_table:&SymbolTable)->Self{
        match expr{
            ExprType::Variable { variable_name } => {
                let mut variadic=ArithOperandVariadic::default();
                variadic.name=variable_name.clone();
                if(!symbol_table.symbols.contains_key(variable_name)){
                    panic!("variable {} not defined",variable_name.clone());
                }
                variadic.name_symbol_id=symbol_table.symbols.get(variable_name).unwrap().id;
                return ArithOperandNode::Variadic(variadic);
            },
            ExprType::Property { property_name, variable } => {
                let mut variadic=ArithOperandVariadic::default();
                if let ExprType::Variable { variable_name }=&**variable{
                    variadic.name=variable_name.clone();
                    if(!symbol_table.symbols.contains_key(variable_name)){
                        panic!("variable {} not defined",variable_name.clone());
                    }
                    variadic.name_symbol_id=symbol_table.symbols.get(variable_name).unwrap().id;
                }
                variadic.prop_name=property_name.to_string();
                return ArithOperandNode::Variadic(variadic);
            },
            ExprType::Label { labels, variable } => todo!(),
            ExprType::List(l) => {
                let mut constant=ArithOperandConstant::default();
                let mut list=Vec::<PropertyValue>::default();
                for l_expr in &**l{
                    list.push(l_expr.expr_to_property_value());
                }
                constant.constant=PropertyValue::List(Box::new(list));
                return ArithOperandNode::Constant(constant);
            }
            ExprType::Parameter(p) => {
                let mut parameter=ArithOperandParameter::default();
                parameter.name=p.clone();
                if(!symbol_table.symbols.contains_key(p)){
                    panic!("parameter {} not defined",p.clone());
                }
                parameter.name_symbol_id=symbol_table.symbols.get(p).unwrap().id;
                return ArithOperandNode::Parameter(parameter);
            },
            ExprType::StringLiteral(s) => {
                let mut constant=ArithOperandConstant::default();
                constant.constant=PropertyValue::String(s.to_string());
                return ArithOperandNode::Constant(constant);
            },
            ExprType::BoolLiteral(b) => {
                let mut constant=ArithOperandConstant::default();
                constant.constant=PropertyValue::Bool(*b);
                return ArithOperandNode::Constant(constant);
            },
            ExprType::NullLiteral() => {
                let mut constant=ArithOperandConstant::default();
                constant.constant=PropertyValue::Never;
                return ArithOperandNode::Constant(constant);
            },
            ExprType::IntegerLiteral(i) => {
                let mut constant=ArithOperandConstant::default();
                constant.constant=PropertyValue::Int64(*i);
                return ArithOperandNode::Constant(constant);
            },
            ExprType::DoubleLiteral(d) => {
                let mut constant=ArithOperandConstant::default();
                constant.constant=PropertyValue::Double((*d).into());
                return ArithOperandNode::Constant(constant);
            }
            _=>todo!("not implemented yet"),
            // ExprType::Filter(_) => todo!(),
            // ExprType::Function(_) => todo!(),
            // ExprType::MapLiteral(_) => todo!(),
            // ExprType::Never() => todo!(),
        }
    }
    //根据符号表中的id重新设置操作数的id
    pub fn realign_alias_id(&mut self,symbol_table:&SymbolTable){
        match self{
            ArithOperandNode::Constant(_) => return,
            ArithOperandNode::Variadic(v) => {
                assert!(symbol_table.symbols.contains_key(&v.name));
                v.name_symbol_id=symbol_table.symbols.get(&v.name).unwrap().id;
            },
            ArithOperandNode::Parameter(p) => {
                assert!(symbol_table.symbols.contains_key(&p.name));
                p.name_symbol_id=symbol_table.symbols.get(&p.name).unwrap().id;
            },
            ArithOperandNode::Never => todo!(),
        }
    }
    pub fn set_operand_variadic(name:String,prop_name:String,symbol_table:&SymbolTable)->Self{
        let mut variadic=ArithOperandVariadic::default();
        variadic.name=name.clone();
        variadic.prop_name=prop_name.clone();
        assert!(symbol_table.symbols.contains_key(&name));
        variadic.name_symbol_id=symbol_table.symbols.get(&name).unwrap().id;
        return ArithOperandNode::Variadic(variadic)
    }
    pub fn set_operand_constant(property:PropertyValue)->Self{
        let mut constant=ArithOperandConstant::default();
        constant.constant=property;
        return ArithOperandNode::Constant(constant);
    }

    pub fn is_variadic(&self)->bool{
        if let ArithOperandNode::Variadic(arg)=self{
            return true;
        }
        return false;
    }
    pub fn is_constant(&self)->bool{
        if let ArithOperandNode::Constant(arg)=self{
            return true;
        }
        return false;
    }
    pub fn to_variadic(&self)->&ArithOperandVariadic{
        if let ArithOperandNode::Variadic(arg)=self{
            return arg;
        }
        else{panic!("not variadic");}
    }
    pub fn to_constant(&self)->&ArithOperandConstant{
        if let ArithOperandNode::Constant(arg)=self{
            return arg;
        }
        else{panic!("not constant");}
    }
    pub fn evaluate(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->Entry{
        match self{
            ArithOperandNode::Constant(arg) => {
                return Entry::Constant(arg.constant.clone());
            },
            ArithOperandNode::Variadic(variadic) => {
                //孩子中实体对应一个entry，根据变量在符号表中的id索引
                let mut entry=&record.values[variadic.name_symbol_id];
                match entry {
                    Entry::Constant(_) => {return entry.clone();},
                    Entry::Node(_) => {
                        if !variadic.prop_name.is_empty(){
                            let property_value=entry.get_entity_field(variadic.prop_name.clone());
                            return Entry::Constant(property_value);
                        }
                        return entry.clone();
                    },
                    Entry::Relationship(_) => {
                        if !variadic.prop_name.is_empty(){
                            let property_value=entry.get_entity_field(variadic.prop_name.clone());
                            return Entry::Constant(property_value);
                        }
                        return entry.clone();
                    },
                    Entry::Never => todo!("empty"),
                }
            },
            ArithOperandNode::Parameter(arg) => {
                if record.values[arg.name_symbol_id].get_type()==RecordEntryType::Never{
                    panic!("Undefined parameter:{:?}",arg);
                }
                return record.values[arg.name_symbol_id].clone();
            },
            ArithOperandNode::Never => panic!("Invalid type"),
        }
    }
}

pub fn mod_(left:&PropertyValue,right:&PropertyValue)->PropertyValue{
    let mut ret=PropertyValue::default();
    if( (!left.is_numeric()&& !left.is_nul()) || (!right.is_numeric()&& !right.is_nul()) ){
        panic!("invalid type,expect integer or float in mod expr");
    }
    if(left.is_nul() || right.is_nul()){
        return ret;
    }
    if(left.is_integer() && right.is_integer()){
        if(right.to_integer()==0){
            panic!("mod by 0");
        }
        ret = PropertyValue::Int64(left.to_integer()%right.to_integer());
    }else{
        //float or double mod
        todo!()
    }
    return ret;
}

pub fn pow(left:&PropertyValue,right:&PropertyValue)->PropertyValue{
    let mut ret=PropertyValue::default();
    if( (!left.is_numeric()&& !left.is_nul()) || (!right.is_numeric()&& !right.is_nul()) ){
        panic!("invalid type,expect integer or float in mul expr");
    }
    if(left.is_nul() || right.is_nul()){
        return ret;
    }
    let left_double= match left.is_integer() {
        true=>{
            F64(left.to_integer() as f64)
        },
        false=>{
            left.to_real()
        }
    };
    let right_double= match  right.is_integer() {
        true=>{
            F64(right.to_integer() as f64)
        },
        false=>{
            right.to_real()
        }
    };
    ret=PropertyValue::Double(F64(left_double.0.powf(right_double.0)));
    return ret;
}

pub fn sub(left:&PropertyValue,right:&PropertyValue)->PropertyValue{
    let mut ret=PropertyValue::default();
    if( (!left.is_numeric()&& !left.is_nul()) || (!right.is_numeric()&& !right.is_nul()) ){
        panic!("invalid type,expect integer or float in sub expr");
    }
    if(left.is_nul() || right.is_nul()){
        return ret;
    }
    if(left.is_integer() && right.is_integer()){
        ret = PropertyValue::Int64(left.to_integer()-right.to_integer());
    }else{
        let left_double= match left.is_integer() {
            true=>{
                F64(left.to_integer() as f64)
            },
            false=>{
                left.to_real()
            }
        };
        let right_double= match  right.is_integer() {
            true=>{
                F64(right.to_integer() as f64)
            },
            false=>{
                right.to_real()
            }
        };
        ret=PropertyValue::Double(F64(left_double.0-right_double.0));
    }
    return ret;
}

pub fn mul(left:&PropertyValue,right:&PropertyValue)->PropertyValue{
    let mut ret=PropertyValue::default();
    if( (!left.is_numeric()&& !left.is_nul()) || (!right.is_numeric()&& !right.is_nul()) ){
        panic!("invalid type,expect integer or float in mul expr");
    }
    if(left.is_nul() || right.is_nul()){
        return ret;
    }
    if(left.is_integer() && right.is_integer()){
        ret = PropertyValue::Int64(left.to_integer()*right.to_integer());
    }else{
        let left_double= match left.is_integer() {
            true=>{
                F64(left.to_integer() as f64)
            },
            false=>{
                left.to_real()
            }
        };
        let right_double= match  right.is_integer() {
            true=>{
                F64(right.to_integer() as f64)
            },
            false=>{
                right.to_real()
            }
        };
        ret=PropertyValue::Double(F64(left_double.0*right_double.0));
    }
    return ret;
}

pub fn div(left:&PropertyValue,right:&PropertyValue)->PropertyValue{
    let mut ret=PropertyValue::default();
    if( (!left.is_numeric()&& !left.is_nul()) || (!right.is_numeric()&& !right.is_nul()) ){
        panic!("invalid type,expect integer or float in mul expr");
    }
    if(left.is_nul() || right.is_nul()){
        return ret;
    }
    if(left.is_integer() && right.is_integer()){
        if(right.to_integer()==0){
            panic!("divided by zero");
        }
        ret = PropertyValue::Int64(left.to_integer()/right.to_integer());
    }else{
        let left_double= match left.is_integer() {
            true=>{
                F64(left.to_integer() as f64)
            },
            false=>{
                left.to_real()
            }
        };
        let right_double= match right.is_integer() {
            true=>{
                F64(right.to_integer() as f64)
            },
            false=>{
                right.to_real()
            }
        };
        if(right_double.0 == 0.0){
            // In neo4j:
            // 0.0 / 0.0 = null
            // 1.0 / 0.0 = ifinity.0
            // -1.0 / 0.0 = -ifinity.0
            todo!();
        }else{
            ret=PropertyValue::Double(F64(left_double.0/right_double.0));
        }
    }
    return ret;
}


pub fn add(left:&PropertyValue,right:&PropertyValue)->PropertyValue{
    let mut ret=PropertyValue::default();
    if( left.is_nul() || right.is_nul()){
        return ret;
    }
    if (left.is_string() || right.is_string()) {
        let str=String::from(left.to_string().clone()+right.to_string());
        ret=PropertyValue::String(str);
    }else if (left.is_numeric() || right.is_numeric()){
        if(left.is_integer() && right.is_integer()){
            ret = PropertyValue::Int64(left.to_integer()+right.to_integer());
        }else{
            let left_double= match left.is_integer() {
                true=>{
                    F64(left.to_integer() as f64)
                },
                false=>{
                    left.to_real()
                }
            };
            let right_double= match  right.is_integer() {
                true=>{
                    F64(right.to_integer() as f64)
                },
                false=>{
                    right.to_real()
                }
            };
            ret=PropertyValue::Double(F64(left_double.0+right_double.0));
        }
    }
    return ret;
}

impl ArithExprNode{
    pub fn to_string(&self)->String{
        return match self{
            ArithExprNode::ArithOperandNode(arg) => arg.to_string(),
            ArithExprNode::ArithOpNode(arg) => arg.to_string(),
            ArithExprNode::Never => {String::default()},
        }
    }
    pub fn new(expr:&ExprType,symbol_table:&SymbolTable)->Self{
        match expr{
            ExprType::Variable { variable_name } => {
                let symbol_node=symbol_table.symbols.get(variable_name);
                if symbol_node.is_some() && symbol_node.unwrap()._type==SymbolNodeType::NamedPath{
                    if(symbol_table.named_paths.contains_key(variable_name)){
                        //路径变量对应一个函数运算，孩子节点为路径模式中变量
                        let mut op_func=ArithOpFunc::default();
                        op_func.set_func(&"topath".to_string());
                        let named_path=*symbol_table.named_paths.get(variable_name).unwrap().clone();
                        let node_pattern=named_path.node_pattern;
                        let pattern_element_chains=named_path.pattern_element_chains;

                        let mut child=ArithOperandNode::new(&ExprType::Variable{variable_name:node_pattern.variable}, &symbol_table);
                        op_func.children.push(ArithExprNode::ArithOperandNode(child));
                        for pattern_ec in pattern_element_chains{
                            let relationship_pattern=pattern_ec.rp;
                            let node_pattern=pattern_ec.node_pattern;
                            let mut child_r=ArithOperandNode::new(&ExprType::Variable{variable_name:relationship_pattern.rd.variable}, &symbol_table);
                            op_func.children.push(ArithExprNode::ArithOperandNode(child_r));
                            let mut child_n=ArithOperandNode::new(&ExprType::Variable{variable_name:node_pattern.variable}, &symbol_table);
                            op_func.children.push(ArithExprNode::ArithOperandNode(child_n));
                        }
                        return ArithExprNode::ArithOpNode(ArithOpNode::Function(op_func));
                    }
                    else{
                        todo!("not implemented yet");
                    }
                }
                else{
                    //其余情况,返回操作数
                    let operand=ArithOperandNode::new(expr, &symbol_table);
                    return ArithExprNode::ArithOperandNode(operand);
                }
            },
            ExprType::CaseExpr { case_expression, alternatives, else_expression } => {
                //case expression? alternatives+ else expression
                //将expression alternatives expression依次放入children
                let mut children=Vec::<ArithExprNode>::default();
                let children_head=ArithExprNode::new(&*case_expression, &symbol_table);
                children.push(children_head);
                for alternative in &**alternatives{
                    let child=ArithExprNode::new(&alternative, &symbol_table);
                    children.push(child);
                }
                let children_tail=ArithExprNode::new(&*else_expression, &symbol_table);
                children.push(children_tail);
                
                let op_case=ArithOpNode::Case(ArithOpCase{ children: Box::new(children)});
                return ArithExprNode::ArithOpNode(op_case);
            },
            ExprType::Filter(filter) => {
                let op_filter=ArithOpNode::Filter(ArithOpFilter { filter: Box::new(filter.clone()) });
                return ArithExprNode::ArithOpNode(op_filter);
            },
            ExprType::List(l) => {
                //[1,2,3]为operand
                //[n.id,n.year]为op,只要list里有一个不是i64,f64,bool,string就为op
                let mut is_opreand=true;
                for l_expr in *l.clone(){
                    if !l_expr.is_literal(){is_opreand=false;}
                }
                if(is_opreand){
                    let operand=ArithOperandNode::new(expr, &symbol_table);
                    return ArithExprNode::ArithOperandNode(operand);
                }
                else{
                    let mut op_list=ArithOpFunc::default();
                    op_list.set_func(&"tolist".to_string());
                    for l_expr in *l.clone(){
                        let child=ArithExprNode::new(&l_expr, &symbol_table);
                        match child{
                            ArithExprNode::ArithOperandNode(_) => {},
                            _=>{panic!("list type wrong");}
                        }
                        op_list.children.push(child);
                    }
                    return ArithExprNode::ArithOpNode(ArithOpNode::Function(op_list));
                }
            },
            ExprType::ListComprehension(lc) => {
                //类似[x IN range(0,10) where x<>3 | x]
                //要把IN前面的变量x加入symbol_table
                let mut op_function=ArithOpFunc::default();
                op_function.set_func(&"tolistcomprehension".to_string());
                
                let mut symbol_table_for_lc=symbol_table.clone();
                symbol_table_for_lc.symbols.insert((*lc)[0].to_String(),
                    SymbolNode::new(symbol_table.symbols.len(), SymbolNodeType::Constant, SymbolNodeScope::Local));
                for lc_expr in &**lc{
                    let mut child=ArithExprNode::default();
                    match lc_expr{
                        ExprType::Never() => {},
                        _=>{child=ArithExprNode::new(&lc_expr, &symbol_table_for_lc);}
                    }
                    op_function.children.push(child);
                }
                return ArithExprNode::ArithOpNode(ArithOpNode::Function(op_function));
            },
            ExprType::Function(vec_expr) => {
                // let mut op_function=ArithOpNode::Function(ArithOpFunc::default());
                let func_name=((*vec_expr)[0].to_String()).to_string();
                match find_func(&func_name){
                    0=>{panic!("no function found");}
                    1=>{
                        let mut op_function=ArithOpFunc::default();
                        op_function.set_func(&func_name);
                        for i in 1..(*vec_expr).len(){
                            let child=ArithExprNode::new(&(*vec_expr)[i], &symbol_table);
                            op_function.children.push(child);
                        }
                        return ArithExprNode::ArithOpNode(ArithOpNode::Function(op_function));
                    }
                    2=>{
                        let mut op_agg_function=ArithOpAggFunc::default();
                        op_agg_function.set_func(&func_name);
                        for i in 1..(*vec_expr).len(){
                            let child=ArithExprNode::new(&(*vec_expr)[i], &symbol_table);
                            op_agg_function.children.push(child);
                        }
                        return ArithExprNode::ArithOpNode(ArithOpNode::AggFunction(op_agg_function));
                    }
                    _=>{panic!("impossible");}
                }
            },
            ExprType::Math(vec_expr) => {
                let mut children=Vec::<ArithExprNode>::default();
                for math_expr in &**vec_expr{
                    let child=ArithExprNode::new(&math_expr, &symbol_table);
                    children.push(child);
                }
                let op_math=ArithOpNode::Math(ArithOpMath{ children: Box::new(children) });
                return ArithExprNode::ArithOpNode(op_math);
            },
            _=>{
                let operand=ArithOperandNode::new(&expr, &symbol_table);
                return ArithExprNode::ArithOperandNode(operand);
            }
        }
    }
    pub fn realign_alias_id(&mut self,symbol_table:&SymbolTable){
        match self{
            ArithExprNode::ArithOperandNode(arg) => {arg.realign_alias_id(&symbol_table)},
            ArithExprNode::ArithOpNode(arg) => {arg.realign_alias_id(&symbol_table)},
            ArithExprNode::Never => {},
        }
    }
    pub fn set_alias(&mut self,alias_:&String){
        if let ArithExprNode::ArithOperandNode(operand)=self{
            if let ArithOperandNode::Variadic(var)=operand{
                var.name=alias_.clone();
            }
        }
    }
    pub fn extract_alias(&self)->HashSet<String>{
        let mut ret=HashSet::<String>::default();
        match self{
            ArithExprNode::ArithOperandNode(operand) => {
                if let ArithOperandNode::Variadic(v)=operand{
                    ret.insert(v.name.clone());
                }
            },
            ArithExprNode::ArithOpNode(op) => {
                match op{
                    ArithOpNode::Function(arg) => {
                        for child in &*arg.children{
                            match child{
                                ArithExprNode::ArithOperandNode(c_operand) => {
                                    match c_operand{
                                        ArithOperandNode::Variadic(arg) => {
                                            ret.insert(arg.name.clone());
                                        },
                                        ArithOperandNode::Parameter(aeg) => {
                                            ret.insert(arg.name.clone());
                                        },
                                        _ => {},
                                    }
                                },
                                ArithExprNode::ArithOpNode(c_op) => {
                                    let c_ret=child.extract_alias();
                                    for s in c_ret{ret.insert(s.clone());}
                                },
                                ArithExprNode::Never => {},
                            }
                        }
                    },
                    ArithOpNode::Math(arg) => {
                        for child in &*arg.children{
                            match child{
                                ArithExprNode::ArithOperandNode(c_operand) => {
                                    match c_operand{
                                        ArithOperandNode::Variadic(arg) => {
                                            ret.insert(arg.name.clone());
                                        },
                                        ArithOperandNode::Parameter(arg) => {
                                            ret.insert(arg.name.clone());
                                        },
                                        _ => {},
                                    }
                                },
                                ArithExprNode::ArithOpNode(c_op) => {
                                    let c_ret=child.extract_alias();
                                    for s in c_ret{ret.insert(s.clone());}
                                },
                                ArithExprNode::Never => {},
                            }
                        }
                    },
                    ArithOpNode::AggFunction(_) => todo!("not implemented agg function extract alias"),
                    _ => {},
                }
            },
            ArithExprNode::Never => {},
        }
        return ret;
    }
    pub fn is_math(&self)->bool{
        if self.is_opreand(){return false;}
        if let ArithOpNode::Math(_)=self.to_op(){return true;}
        return false;
    }
    pub fn is_aggregate(&self)->bool{
        if self.is_opreand(){return false;}
        if let ArithOpNode::AggFunction(_)=self.to_op(){return true;}
        return false;
    }

    pub fn contains_aggregation(&self)->bool{
        if let ArithExprNode::ArithOpNode(op)=self{
            if let ArithOpNode::AggFunction(_)=op{return true;}
            match op{
                ArithOpNode::Function(arg) => {
                    for child in &*arg.children{
                        if child.contains_aggregation(){return true;}
                    }
                },
                ArithOpNode::Case(arg) => {
                    for child in &*arg.children{
                        if child.contains_aggregation(){return true;}
                    }
                },
                ArithOpNode::Math(arg) => {
                    for child in &*arg.children{
                        if child.contains_aggregation(){return true;}
                    }
                },
                _ => {return false;}
            }
        }
        return false;
    }
    pub fn is_opreand(&self)->bool{
        if let ArithExprNode::ArithOperandNode(arg)=self{
            return true;
        }
        return false;
    }

    pub fn is_math_operator(&self)->bool{
        if let ArithExprNode::ArithOperandNode(arg)=self{
            if let ArithOperandNode::Constant(c)=arg{
                if let PropertyValue::String(s)=&c.constant{
                    if s=="%" || s=="*" || s=="+" || s=="-" || s=="/" || s=="^"{
                        return true;
                    }
                    else{return false;}
                }
                else{return false;}
            }
            else{return false;}
        }
        else{return false;}
    }

    pub fn to_operand(&self)->&ArithOperandNode{
        if let ArithExprNode::ArithOperandNode(arg)=self{
            return arg;
        }
        else{panic!("not operand");}
    }

    pub fn to_mut_op(&mut self)->&mut ArithOpNode{
        if let ArithExprNode::ArithOpNode(arg)=self{
            return arg;
        }
        else{panic!("not op");}
    }
    pub fn to_op(&self)->&ArithOpNode{
        if let ArithExprNode::ArithOpNode(arg)=self{
            return arg;
        }
        else{panic!("not op");}
    }
    pub fn evaluate(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->Entry{
        match self{
            ArithExprNode::ArithOperandNode(arg) => {return arg.evaluate( runtime_context, record);},
            ArithExprNode::ArithOpNode(arg) => {return arg.evaluate(runtime_context,record);},
            ArithExprNode::Never => {return Entry::default();},
        }
    }

    pub fn aggregate(&mut self,runtime_context:&mut RuntimeContext,record:&Record){
        if !self.is_opreand(){
            match self.to_mut_op(){
                ArithOpNode::Function(arg) => {
                    for child in &mut *arg.children{
                        child.aggregate(runtime_context, record);
                    }
                },
                ArithOpNode::Case(arg) => {
                    for child in &mut *arg.children{
                        child.aggregate(runtime_context, record);
                    }
                },
                ArithOpNode::Math(arg) => {
                    for child in &mut *arg.children{
                        child.aggregate(runtime_context, record);
                    }
                },
                ArithOpNode::AggFunction(arg) => {
                    let mut args=Vec::<Entry>::default();
                    for child in &mut *arg.children{
                        args.push(child.evaluate(runtime_context, record));
                    }
                    arg.agg_function.step(args);
                },
                _ => {},
            }
        }
    }

    pub fn reduce(&mut self,runtime_context:&mut RuntimeContext){
        if !self.is_opreand(){
            match self.to_mut_op(){
                ArithOpNode::Function(arg) => {
                    for child in &mut *arg.children{
                        child.reduce(runtime_context);
                    }
                },
                ArithOpNode::Case(arg) => {
                    for child in &mut *arg.children{
                        child.reduce(runtime_context);
                    }
                },
                ArithOpNode::Math(arg) => {
                    for child in &mut *arg.children{
                        child.reduce(runtime_context);
                    }
                },
                ArithOpNode::AggFunction(arg) => {
                    arg.result=arg.agg_function.reduce();
                },
                _ => {},
            }
        }
    }
}

