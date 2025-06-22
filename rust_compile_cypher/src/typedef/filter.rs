use crate::typedef::{arithmetic_expression::ArithExprNode, RecordEntryType};
use crate::typedef::ExprType;
use crate::ops::{Ops, OpProduceResults};
use std::{fmt::Debug, collections::HashSet,rc::Rc,cell::RefCell};

use super::{symbol_table, SymbolTable, runtime_context::RuntimeContext, Record, Entry};

#[derive(Debug,Clone,PartialEq)]
pub enum FilterType {
    EMPTY,
    UNARY,
    BINARY,
    RANGE_FILTER,
    TEST_NULL_FILTER,
    TEST_IN_FILTER,
    TEST_EXISTS_FILTER,
    LABEL_FILTER,
    STRING_FILTER,
    Never,
}

impl Default for FilterType{
    fn default() -> Self { FilterType::Never }
}

#[derive(Clone,PartialEq,Eq)]
pub enum Filter{
    LabelFilter(LabelFilter),
    RangeFilter(RangeFilter),
    StringFilter(StringFilter),
    InFilter(InFilter),
    IsNullFilter(IsNullFilter),
    Binary(Box<Filter>,Box<Filter>,LogicalOp),//二元逻辑操作数对两个filter进行操作
    Unary(Box<Filter>,LogicalOp),//一元逻辑操作数对一个filter进行操作
    Never,
}

impl Default for Filter{
    fn default() -> Self { Filter::Never }
}

impl Debug for Filter{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LabelFilter(arg0) => {
                writeln!(f,"\n          LabelFilter:");
                writeln!(f,"            name:{}",arg0.name);
                writeln!(f,"            labels:");
                for label in &arg0.labels{
                    writeln!(f,"{}  ",label);
                }
            },
            Self::RangeFilter(arg0) => {
                writeln!(f,"\n          RangeFilter:");
                writeln!(f,"            Compare_op:{:?}",arg0.compare_op);
                writeln!(f,"            left:{:?}",arg0.arith_expr_left);
                writeln!(f,"            right:{:?}",arg0.arith_expr_right);
            },
            Self::StringFilter(arg0) => {
                writeln!(f,"\n          StringFilter:");
                writeln!(f,"            Compare_op:{:?}",arg0.compare_op);
                writeln!(f,"            left:{:?}",arg0.arith_expr_left);
                writeln!(f,"            right:{:?}",arg0.arith_expr_right);
            },
            Self::InFilter(arg0) => {
                writeln!(f,"\n          InFilter:");
                writeln!(f,"            left:{:?}",arg0.arith_expr_left);
                writeln!(f,"            right:{:?}",arg0.arith_expr_right);
            },
            Self::IsNullFilter(arg0) => {
                writeln!(f,"\n          IsNullFilter:");
                writeln!(f,"            is_null_op:{}",arg0.is_null_op);
                writeln!(f,"            arith_expr:{:?}",arg0.arith_expr);
            },
            Self::Binary(arg0, arg1, arg2) => {
                writeln!(f,"\n          BinaryFilter:");
                writeln!(f,"            logical_op:{:?}",arg2);
                writeln!(f,"            left_filter:{:?}",arg0);
                writeln!(f,"            right_filter:{:?}",arg1);
            },
            Self::Unary(arg0, arg1) => {
                writeln!(f,"\n          UnaryFilter:");
                writeln!(f,"            logical_op:{:?}",arg1);
                writeln!(f,"            filter:{:?}",arg0);
            },
            Self::Never => {writeln!(f, "Filter Never");},
        }
        return Ok(());
    }
}

impl Filter{
    pub fn to_string(&self)->String{
        match self{
            Filter::LabelFilter(arg) => arg.to_string(),
            Filter::RangeFilter(arg) => arg.to_string(),
            Filter::StringFilter(arg) => arg.to_string(),
            Filter::InFilter(arg) => arg.to_string(),
            Filter::IsNullFilter(arg) => arg.to_string(),
            Filter::Binary(left, right, logical_op) => {
                match logical_op {
                    LogicalOp::LBR_AND => {return left.to_string()+" && "+&right.to_string()},
                    LogicalOp::LBR_OR => {return left.to_string()+" || "+&right.to_string()},
                    LogicalOp::LBR_XOR => {return left.to_string()+" ^ "+&right.to_string()},
                    _ => {panic!("Binary filter need and,or,xor")},
                }
            },
            Filter::Unary(filter, logical_op) => {
                if *logical_op==LogicalOp::LBR_NOT{
                    return "!".to_owned()+&filter.to_string();
                }
                else {
                    return filter.to_string();
                }
            },
            Filter::Never => panic!("Unary filter need not"),
        }
    }
    pub fn to_range_filter(&self)->&RangeFilter{
        if let Filter::RangeFilter(arg)=self{
            return arg;
        }
        else{panic!("not range filter")}
    }
    pub fn realign_alias_id(&mut self,symbol_table:&SymbolTable){
        match self{
            Filter::LabelFilter(l) => {},
            Filter::RangeFilter(r) => {
                r.arith_expr_left.realign_alias_id(symbol_table);
                r.arith_expr_right.realign_alias_id(symbol_table);
            },
            Filter::StringFilter(s) => {
                s.arith_expr_left.realign_alias_id(symbol_table);
                s.arith_expr_right.realign_alias_id(symbol_table);
            },
            Filter::InFilter(i) => {
                i.arith_expr_left.realign_alias_id(symbol_table);
                i.arith_expr_right.realign_alias_id(symbol_table);
            },
            Filter::IsNullFilter(i) => {
                i.arith_expr.realign_alias_id(symbol_table);
            },
            Filter::Binary(l, r, op) => {
                (*l).realign_alias_id(symbol_table);
                (*r).realign_alias_id(symbol_table);
            },
            Filter::Unary(u, op) => {
                (*u).realign_alias_id(symbol_table);
            },
            Filter::Never => {},
        }
    }
    pub fn is_empty(&self)->bool{
        return match self{
            Filter::Never => true,
            _=>false,
        }
    }
    pub fn alias(&self)->HashSet<String>{
        let mut ret=HashSet::<String>::default();
        match self{
            Filter::LabelFilter(arg) => return arg.alias(),
            Filter::RangeFilter(arg) => return arg.alias(),
            Filter::StringFilter(arg) => return arg.alias(),
            Filter::InFilter(arg) => return arg.alias(),
            Filter::IsNullFilter(arg) => return arg.alias(),
            Filter::Binary(arg1, arg2, _) => {
                ret=arg1.alias();
                let right=arg2.alias();
                for s in &right{ret.insert(s.to_string());}
                return ret;
            },
            Filter::Unary(arg, _) => return arg.alias(),
            Filter::Never => return ret,
        }
    }
    pub fn get_type(&self)->FilterType{
        match self{
            Filter::LabelFilter(_) => FilterType::LABEL_FILTER,
            Filter::RangeFilter(_) => FilterType::RANGE_FILTER,
            Filter::StringFilter(_) => FilterType::STRING_FILTER,
            Filter::InFilter(_) => FilterType::TEST_IN_FILTER,
            Filter::IsNullFilter(_) => FilterType::TEST_NULL_FILTER,
            Filter::Binary(_, _, _) => FilterType::BINARY,
            Filter::Unary(_, _) => FilterType::UNARY,
            Filter::Never => FilterType::Never,
        }
    }
    pub fn has_logical_op(&self)->bool{
        return match self{
            Filter::Binary(_, _, _) => true,
            Filter::Unary(_, _) => true,
            _ => false,
        }
    }
    pub fn to_binary(&self)->BinaryFilter{
        if let Filter::Binary(l,r,op)=self{
            return BinaryFilter{ left: l.clone(), right: r.clone(), logical_op: op.clone() };
        }
        else {panic!("not binary");}
    }
    pub fn contain_alias(&self,vec_string:Vec<String>)->bool{
        match self{
            Filter::LabelFilter(arg) => return arg.contain_alias(vec_string),
            Filter::RangeFilter(arg) => return arg.contain_alias(vec_string),
            Filter::StringFilter(arg) => return arg.contain_alias(vec_string),
            Filter::InFilter(arg) => return arg.contain_alias(vec_string),
            Filter::IsNullFilter(arg) => return arg.contain_alias(vec_string),
            Filter::Binary(l, r, op) => {
                return !l.is_empty() && !r.is_empty() && (l.contain_alias(vec_string.clone())|| r.contain_alias(vec_string.clone()));
            },
            Filter::Unary(f, op) => {
                return f.is_empty()&&f.contain_alias(vec_string);
            },
            Filter::Never => return false,
        }
    }

    pub fn do_filter(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->bool{
        match self{
            Filter::LabelFilter(arg) => return arg.do_filter(runtime_context, record),
            Filter::RangeFilter(arg) => return arg.do_filter(runtime_context, record),
            Filter::StringFilter(arg) => return arg.do_filter(runtime_context, record),
            Filter::InFilter(arg) => return arg.do_filter(runtime_context, record),
            Filter::IsNullFilter(arg) => return arg.do_filter(runtime_context, record),
            Filter::Binary(left, right, logical_op) => {
                match logical_op{
                    LogicalOp::LBR_AND => {
                        return left.do_filter(runtime_context, record)&& right.do_filter(runtime_context, record);
                    },
                    LogicalOp::LBR_OR => {
                        return left.do_filter(runtime_context, record)|| right.do_filter(runtime_context, record);
                    },
                    LogicalOp::LBR_XOR => {
                        return left.do_filter(runtime_context, record)!= right.do_filter(runtime_context, record);
                    },
                    _ => panic!("not binary"),
                }
            },
            Filter::Unary(filter, logical_op) => {
                match logical_op {
                    LogicalOp::LBR_NOT => {
                        return !filter.do_filter(runtime_context, record);
                    },
                    _ => panic!("not binary"),
                }
            },
            Filter::Never => todo!(),
        }
    }
    //判断出现的logical_op是否只有and
    pub fn is_logical_op_only_and(&self)->bool{
        match self{
            Filter::Binary(l, r, logical_op) => {
                if *logical_op!=LogicalOp::LBR_AND{return false;}
                return l.is_logical_op_only_and()&&r.is_logical_op_only_and();
            },
            Filter::Unary(expr, logical_op) => {return false;},
            _=>{return true;},
        }
    }
    //判断出现的logical_op是否只有or
    pub fn is_logical_op_only_or(&self)->bool{
        match self{
            Filter::Binary(l, r, logical_op) => {
                if *logical_op!=LogicalOp::LBR_OR{return false;}
                return l.is_logical_op_only_or()&&r.is_logical_op_only_or();
            },
            Filter::Unary(expr, logical_op) => {return false;},
            _=>{return true;},
        }
    }
}
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct BinaryFilter{
    pub left:Box<Filter>,
    pub right:Box<Filter>,
    pub logical_op:LogicalOp,
}
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct RangeFilter{
    pub compare_op:CompareOp,
    pub arith_expr_left:ArithExprNode,
    pub arith_expr_right:ArithExprNode,
}

impl RangeFilter{
    pub fn to_string(&self)->String{
        let mut res="{".to_string();
        res.push_str(&self.arith_expr_left.to_string());
        match self.compare_op{
            CompareOp::LBR_EQ => res.push_str(" = "),
            CompareOp::LBR_NEQ => res.push_str(" != "),
            CompareOp::LBR_LT => res.push_str(" < "),
            CompareOp::LBR_LE => res.push_str(" <= "),
            CompareOp::LBR_GT => res.push_str(" > "),
            CompareOp::LBR_GE => res.push_str(" >= "),
            CompareOp::Never => todo!(),
        }
        res.push_str(&self.arith_expr_right.to_string());
        res.push_str("}");
        return res;
    }
    pub fn alias(&self)->HashSet<String>{
        let mut ret=HashSet::<String>::default();
        let left=self.arith_expr_left.extract_alias();
        let right=self.arith_expr_right.extract_alias();
        for s in &left{ret.insert(s.clone());}
        for s in &right{ret.insert(s.clone());}
        return ret;
    }
    pub fn contain_alias(&self,vec_string:Vec<String>)->bool{
        let alias=self.alias();
        if alias.is_empty(){return false;}
        let mut set_string=HashSet::<String>::default();
        for s in vec_string{set_string.insert(s);}
        let intersection=alias.intersection(&set_string);
        return intersection.count()==alias.len();
    }
    pub fn do_filter(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->bool{
        let left=&self.arith_expr_left.evaluate(runtime_context, record);
        let right=&self.arith_expr_right.evaluate(runtime_context, record);
        if left.get_type()!=right.get_type(){return false;}
        if let Entry::Constant(c)=left{
            //-1表示有非数字的存在,0表示self小,1表示相等,2表示self大
            let compare=left.to_constant().compare_between_int_and_double(right.to_constant());
            return match self.compare_op{
                CompareOp::LBR_EQ => {
                    if compare==-1{left.to_constant()==right.to_constant()}
                    else {compare==1}
                },
                CompareOp::LBR_NEQ => {
                    if compare==-1{left.to_constant()!=right.to_constant()}
                    else {compare!=1}
                },
                CompareOp::LBR_LT => {
                    if compare==-1{left.to_constant()<right.to_constant()}
                    else{compare==0}
                },
                CompareOp::LBR_LE => {
                    if compare==-1{left.to_constant()<=right.to_constant()}
                    else{compare<2}
                },
                CompareOp::LBR_GT => {
                    if compare==-1{left.to_constant()>right.to_constant()}
                    else{compare==2}
                },
                CompareOp::LBR_GE => {
                    if compare==-1{left.to_constant()>=right.to_constant()}
                    else{compare>0}
                },
                CompareOp::Never => false,
            }
        }
        else{return false;}//
    }
}
#[derive(Default,Debug,Clone,PartialEq,Eq)]
//labels即对name代表的变量的限制,该变量的labels要在filter labels中
pub struct LabelFilter{
    pub name:String,
    pub labels:Vec<String>
}
impl LabelFilter{
    pub fn to_string(&self)->String{
        let mut res="{".to_string();
        res.push_str(&self.name);
        res.push_str(":(");
        for label in &self.labels{
            res.push_str(&label);
            res.push_str(",");
        }
        if !self.labels.is_empty(){res.pop();}
        res.push_str(")}");
        return res;
    }
    pub fn alias(&self)->HashSet<String>{
        let mut ret=HashSet::<String>::default();
        ret.insert(self.name.clone());
        return ret;
    }
    pub fn contain_alias(&self,vec_string:Vec<String>)->bool{
        for s in vec_string{
            if s==self.name{return true;}
        }
        return false;
    }
    pub fn do_filter(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->bool{
        assert!(!record.symbol_table.is_empty()&&record.symbol_table.symbols.contains_key(&self.name));
        let index=record.symbol_table.symbols.get(&self.name).unwrap().id;
        assert!(record.values[index].get_type()==RecordEntryType::Node);
        let node=record.values[index].to_node().clone();
        assert!(node.borrow().iterator.is_valid(runtime_context));
        //todo isvalid after materialize
        for label in &node.borrow().iterator.get_curr_node().labels{
            if !self.labels.contains(label){return false;}
        }
        return true;
    }
}

//String过滤器包括字符运算符、左右表达式
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct StringFilter{
    pub compare_op:StringCompareOp,
    pub arith_expr_left:ArithExprNode,
    pub arith_expr_right:ArithExprNode,
}
impl StringFilter{
    pub fn to_string(&self)->String{
        let mut res="{".to_string();
        res.push_str(&self.arith_expr_left.to_string());
        match self.compare_op{
            StringCompareOp::STARTS_WITH => res.push_str(" STARTS WITH "),
            StringCompareOp::ENDS_WITH => res.push_str(" ENDS WITH "),
            StringCompareOp::CONTAINS => res.push_str(" CONTAINS "),
            StringCompareOp::Never => todo!(),
        }
        res.push_str(&self.arith_expr_right.to_string());
        res.push_str("}");
        return res;
    }
    pub fn alias(&self)->HashSet<String>{
        let mut ret=HashSet::<String>::default();
        let left=self.arith_expr_left.extract_alias();
        let right=self.arith_expr_right.extract_alias();
        for s in &left{ret.insert(s.clone());}
        for s in &right{ret.insert(s.clone());}
        return ret;
    }
    pub fn contain_alias(&self,vec_string:Vec<String>)->bool{
        let alias=self.alias();
        if alias.is_empty(){return false;}
        let mut set_string=HashSet::<String>::default();
        for s in vec_string{set_string.insert(s);}
        let intersection=alias.intersection(&set_string);
        return intersection.count()==alias.len();
    }
    pub fn do_filter(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->bool{
        let left=self.arith_expr_left.evaluate(runtime_context, record);
        let right=self.arith_expr_right.evaluate(runtime_context, record);
        if !left.to_constant().is_string()||!right.to_constant().is_string(){
            return false;
        }
        let left_string=left.to_constant().to_string();
        let right_string=right.to_constant().to_string();
        if left_string.len()<right_string.len(){return false;}
        match self.compare_op{
            StringCompareOp::STARTS_WITH => return &left_string[..right_string.len()]==&right_string[..],
            StringCompareOp::ENDS_WITH => return &left_string[(left_string.len()-right_string.len())..]==&right_string[..],
            StringCompareOp::CONTAINS => return left_string.contains(right_string),
            StringCompareOp::Never => todo!(),
        }
        return true;
    }
}
//包含左右表达式
#[derive(Default,Debug,Clone)]
//n.name in ["John","Tom"]
pub struct InFilter{
    pub arith_expr_left:ArithExprNode,
    pub arith_expr_right:ArithExprNode,
    pub producer_op:Option<Rc<RefCell<dyn Ops>>>,
}
impl PartialEq for InFilter{
    fn eq(&self, other: &Self) -> bool {
        if(self.arith_expr_left == other.arith_expr_left && self.arith_expr_right == other.arith_expr_right){
            if self.producer_op.is_none()&&other.producer_op.is_none(){return true;}
            if self.producer_op.is_none()||other.producer_op.is_none(){return false;}
            return Rc::ptr_eq(&self.producer_op.as_ref().unwrap(), &other.producer_op.as_ref().unwrap());
        }
        return false;
    }
}
impl Eq for InFilter{}
impl InFilter{
    pub fn to_string(&self)->String{
        let mut res="{".to_string();
        res.push_str(&self.arith_expr_left.to_string());
        res.push_str(" IN ");
        res.push_str(&self.arith_expr_right.to_string());
        res.push_str("}");
        return res;
    }
    pub fn alias(&self)->HashSet<String>{
        return self.arith_expr_left.extract_alias();
    }
    pub fn contain_alias(&self,vec_string:Vec<String>)->bool{
        let alias=self.alias();
        if alias.is_empty(){return false;}
        let mut set_string=HashSet::<String>::default();
        for s in vec_string{set_string.insert(s);}
        let intersection=alias.intersection(&set_string);
        return intersection.count()==alias.len();
    }
    pub fn do_filter(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->bool{
        let left=self.arith_expr_left.evaluate(runtime_context, record);
        let right=self.arith_expr_right.evaluate(runtime_context, record);
        if left.is_list()||!right.is_list(){todo!("infilter need scalar in list")}
        if self.producer_op.is_some(){
            //改成set优化
            return right.to_constant().to_list().contains(left.to_constant());
        }
        else{
            return right.to_constant().to_list().contains(left.to_constant());
        }
    }
}


//只包含左表达式
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct IsNullFilter{
    pub is_null_op:bool,//true为is null,false为is not null
    pub arith_expr:ArithExprNode,
}

impl IsNullFilter{
    pub fn to_string(&self)->String{
        let mut res="{".to_string();
        res.push_str(&self.arith_expr.to_string());
        if self.is_null_op{res.push_str(" IS NULL}");}
        else{res.push_str(" IS NOT NULL}");}
        return res;
    }
    pub fn alias(&self)->HashSet<String>{
        return self.arith_expr.extract_alias();
    }
    pub fn contain_alias(&self,vec_string:Vec<String>)->bool{
        let alias=self.alias();
        if alias.is_empty(){return false;}
        let mut set_string=HashSet::<String>::default();
        for s in vec_string{set_string.insert(s);}
        let intersection=alias.intersection(&set_string);
        return intersection.count()==alias.len();
    }
    pub fn do_filter(&mut self,runtime_context:&mut RuntimeContext,record:&Record)->bool{
        let entry=self.arith_expr.evaluate(runtime_context, record);
        return entry.to_constant().is_nul()==self.is_null_op;
    }
}

//比较运算
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum CompareOp {
    LBR_EQ, 
    LBR_NEQ,
    LBR_LT, 
    LBR_LE, 
    LBR_GT, 
    LBR_GE,
    Never,
}

impl Default for CompareOp{
    fn default() -> Self { CompareOp::Never }
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct PartialComparisonExpression{
    pub compare_op:CompareOp,
    pub expr:ExprType,
}
//逻辑运算
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum LogicalOp {
    // LBR_EMPTY, 
    LBR_AND, 
    LBR_OR, 
    LBR_NOT, 
    LBR_XOR,
    Never,
}

impl Default for LogicalOp{
    fn default() -> Self { LogicalOp::Never }
}
//字符运算
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum StringCompareOp {
    STARTS_WITH,
    ENDS_WITH,
    CONTAINS,
    // REGEXP,
    Never,
}

impl Default for StringCompareOp{
    fn default() -> Self { StringCompareOp::Never }
}

#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct StringPredicateExpression{
    pub compare_op:StringCompareOp,
    pub expr:ExprType,
}

