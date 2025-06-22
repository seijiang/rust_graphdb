use std::collections::HashMap;
use std::fmt::Debug;
use chrono::NaiveDate;
use chrono::NaiveDateTime;
use eq_float::F64;
use crate::typedef::filter::*;
use crate::typedef::PropertyValue;


#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ExprTypeName{
    Variable,
    Property,
    Label,
    Case,
    Filter,
    List,
    ListComprehension,
    Function,
    Math,
    Parameter,
    StringLiteral,
    BoolLiteral,
    NullLiteral,
    IntegerLiteral,
    DoubleLiteral,
    MapLiteral,
    Never,
}

impl Default for ExprTypeName {
    fn default() -> Self { ExprTypeName::Never }
}


//Exprssion对应的部分数据结构
#[derive(Clone,PartialEq,Eq)]
pub enum ExprType{
    Variable{variable_name:String},
    Property{property_name:String,variable:Box<ExprType>},
    Label{labels:Box<Vec<String>>,variable:Box<ExprType>},
    CaseExpr{case_expression:Box<ExprType>,alternatives:Box<Vec<ExprType>>,else_expression:Box<ExprType>},
    Filter(Filter),
    List(Box<Vec<ExprType>>),
    ListComprehension(Box<Vec<ExprType>>),
    Function(Box<Vec<ExprType>>),
    Math(Box<Vec<ExprType>>),
    Parameter(String),
    StringLiteral(String),
    BoolLiteral(bool),
    NullLiteral(),
    IntegerLiteral(i64),
    DoubleLiteral(F64),
    MapLiteral(Box<HashMap<String,ExprType>>),
    Never(),
}

// #[derive(Debug, Default, Clone, Copy,PartialEq)]
// pub struct F64(pub f64);
// impl Eq for F64{
//     fn assert_receiver_is_total_eq(&self) {}
// }
impl Default for ExprType {
    fn default() -> Self { ExprType::Never() }
}

impl Debug for ExprType{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Variable { variable_name } => {
                writeln!(f,"\n        Variable Expr:");
                writeln!(f,"          name:{}",variable_name);
            },
            Self::Property { property_name, variable } => {
                writeln!(f,"\n        Property Expr:");
                writeln!(f,"          property_name:{:?}",property_name);
                writeln!(f,"          variable:{:?}",variable);
            },
            Self::Label { labels, variable } => {
                writeln!(f,"\n        Label Expr:");
                writeln!(f,"          labels:");
                for label in &**labels{
                    write!(f,"{}  ",label);
                }
                writeln!(f,"\n          variable:{:?}",variable);
            },
            Self::CaseExpr { case_expression, alternatives, else_expression } => {
                writeln!(f,"\n        Case Expr:");
                writeln!(f,"          case_expression:{:?}",case_expression);
                writeln!(f,"          alternatives:");
                for alternative in &**alternatives{
                    writeln!(f,"  {:?}",alternative);
                }
                writeln!(f,"\n          else_expression:{:?}",else_expression);
            },
            Self::Filter(arg0) => {
                writeln!(f,"\n        Filter Expr:");
                writeln!(f,"{:?}",arg0);
            },
            Self::List(arg0) => {
                writeln!(f,"\n        List Expr:");
                writeln!(f,"          exprs:");
                for expr in &**arg0{
                    writeln!(f,"  {:?}",expr);
                }
            },
            Self::ListComprehension(arg0) => {
                writeln!(f,"\n        List Comprehension Expr:");
                writeln!(f,"          exprs:");
                for expr in &**arg0{
                    writeln!(f,"  {:?}",expr);
                }
            },
            Self::Function(arg0) => {
                writeln!(f,"\n        Function Expr:");
                writeln!(f,"          exprs:");
                for expr in &**arg0{
                    writeln!(f,"  {:?}",expr);
                }
            },
            Self::Math(arg0) => {
                writeln!(f,"\n        Math Expr:");
                writeln!(f,"          exprs:");
                for expr in &**arg0{
                    writeln!(f,"  {:?}",expr);
                }
            },
            Self::Parameter(arg0) => {
                writeln!(f,"\n        Parameter Expr:");
                writeln!(f,"          parameter:{}",arg0);
            },
            Self::StringLiteral(arg0) => {
                writeln!(f,"\n        String Literal Expr:");
                writeln!(f,"          string:{}",arg0);
            },
            Self::BoolLiteral(arg0) => {
                writeln!(f,"\n        Bool Literal Expr:");
                writeln!(f,"          value:{}",arg0);
            },
            Self::NullLiteral() => {
                writeln!(f,"\n        Null Literal Expr");
            },
            Self::IntegerLiteral(arg0) => {
                writeln!(f,"\n        Integer Literal Expr:");
                writeln!(f,"          value:{}",arg0);
            },
            Self::DoubleLiteral(arg0) => {
                writeln!(f,"\n        Double Literal Expr:");
                writeln!(f,"          value:{}",arg0);
            },
            Self::MapLiteral(arg0) => {
                writeln!(f,"\n        Map Literal Expr:");
                writeln!(f,"        map:");
                for value in &**arg0{
                    writeln!(f,"          string:{}",value.0);
                    writeln!(f,"          expr:\n  {:?}",value.1);
                }
            },
            Self::Never() => {
                writeln!(f,"Expr Never");
            },
            ExprType::Variable { variable_name } => todo!(),
            ExprType::Property { property_name, variable } => todo!(),
            ExprType::Label { labels, variable } => todo!(),
            ExprType::CaseExpr { case_expression, alternatives, else_expression } => todo!(),
            ExprType::Filter(_) => todo!(),
            ExprType::List(_) => todo!(),
            ExprType::ListComprehension(_) => todo!(),
            ExprType::Function(_) => todo!(),
            ExprType::Math(_) => todo!(),
            ExprType::Parameter(_) => todo!(),
            ExprType::StringLiteral(_) => todo!(),
            ExprType::BoolLiteral(_) => todo!(),
            ExprType::NullLiteral() => todo!(),
            ExprType::IntegerLiteral(_) => todo!(),
            ExprType::DoubleLiteral(_) => todo!(),
            ExprType::MapLiteral(_) => todo!(),
            ExprType::Never() => todo!(),
        }
        return Ok(());
    }
}
impl ExprType{
    pub fn to_Int(&self)->i64{
        if let ExprType::IntegerLiteral(i)=self{
            return *i;
        }
        else{panic!("wrong expression type");}
    }
    pub fn to_Double(&self)->f64{
        if let ExprType::DoubleLiteral(d)=self{
            return (*d).into();
        }
        else{panic!("wrong expression type");}
    }
    pub fn to_bool(&self)->bool{
        if let ExprType::BoolLiteral(b)=self{
            return *b;
        }
        else{panic!("wrong expression type");}
    }
    //variable,parameter,stringliteral
    pub fn to_String(&self)->String{
        match self{
            ExprType::Variable { variable_name } => {return (*variable_name.clone()).to_string();},
            ExprType::Parameter(arg) => {return (*arg.clone()).to_string();},
            ExprType::StringLiteral(arg) => {return (*arg.clone()).to_string();},
            ExprType::Property { property_name, variable }=>{ 
                return String::from(variable.to_String()+"."+&property_name.to_string());
            },
            ExprType::IntegerLiteral(i)=>{
                return i.to_string();
            },
            ExprType::Math(exprs)=>{
                let mut str=String::default();
                for expr in exprs.as_ref() {
                    str=String::from(str+&expr.to_String()+",");
                }
                str[0..str.len()-1].to_string()
            },
            ExprType::DoubleLiteral(arg)=>{
                return String::from(arg.0.to_string());
            },
            ExprType::Function(arg)=>{
                let mut str=String::default();
                if arg.is_empty(){return str;}
                str.push_str(&arg[0].to_String());
                str.push_str("(");
                assert!(arg[1].get_type()==ExprTypeName::BoolLiteral);
                if arg[1].to_bool(){str.push_str("Distinct ");}
                for i in 2..arg.len(){
                    if i>2{str.push_str(",");}
                    str.push_str(&arg[i].to_String());
                }
                str.push_str(")");
                return str;
            }
            ExprType::Label { labels, variable } => {
                let mut res=String::default();
                res.push_str(&format!("labels:{:?}",labels));
                return res;
            },
            ExprType::CaseExpr { case_expression, alternatives, else_expression } => {
                let mut res=String::default();
                res.push_str(&format!("case_expr:{}",case_expression.to_String()));
                res.push_str("alternatives:");
                for alternative in &**alternatives{
                    res.push_str(&alternative.to_String());
                    res.push_str(",");
                }
                res.push_str(&format!("else_expr:{}",else_expression.to_String()));
                return res;
            },
            ExprType::Filter(f) => return f.to_string(),
            ExprType::List(l) => {
                let mut str=String::default();
                for expr in l.as_ref() {
                    str=String::from(str+&expr.to_String()+",");
                }
                str[0..str.len()-1].to_string()
            },
            ExprType::ListComprehension(l) => {
                let mut res=String::default();
                res.push_str(&format!("[{} IN {} ",l[0].to_String(),l[1].to_String()));
                if l[2].get_type()!=ExprTypeName::Never{
                    res.push_str(&format!("WHERE {}",l[2].to_String()));
                }
                res.push_str(&format!(" | {}]",l[3].to_String()));
                return res;
            },
            ExprType::BoolLiteral(b) => {
                if *b{return "true".to_string();}
                else{return "false".to_string();}
            },
            ExprType::MapLiteral(m) => {
                let mut res=String::default();
                res.push_str("{");
                for item in &**m{
                    res.push_str(&format!("\"{}\":",item.0));
                    res.push_str(&format!("\"{}\",",item.1.to_String()));
                }
                res.push_str("}");
                return res;
            },
            _ => {return "null".to_string();},
            // _=>panic!("wrong expression type")
        }
    }
    pub fn to_filter(&self)->Filter{
        if let ExprType::Filter(f)=self{
            return (f.clone());
        }
        else{panic!("wrong expression type");}
    }
    //(String,String)为variable name,property name
    pub fn to_property(&self)->(String,String){
        if let ExprType::Property { property_name, variable }=self{
            if !(variable.get_type()==ExprTypeName::Variable){todo!("not implemented yet")}
            return (variable.to_String().clone(),property_name.clone());
        }
        else{panic!("not property expression")}
    }
    pub fn label_to_filter(&mut self){
        let mut filter=LabelFilter::default();
        if let ExprType::Label { labels, variable }=self{
            if let ExprType::Variable { variable_name }=*variable.clone(){
                filter=LabelFilter{ name: variable_name.to_string(), labels: labels.to_vec() };
                std::mem::swap(self, &mut ExprType::Filter(Filter::LabelFilter(filter)));
            }
        }
        else{panic!("Exprtype not label");}
    }
    pub fn is_literal(&self)->bool{
        match self{
            ExprType::StringLiteral(_) => {return true;},
            ExprType::BoolLiteral(_) => {return true;},
            ExprType::IntegerLiteral(_) => {return true;},
            ExprType::DoubleLiteral(_) => {return true;},
            _=>{return false;}
        }
    }
    pub fn expr_to_property_value(&self)->PropertyValue{
        match self{
            ExprType::Variable { variable_name } => PropertyValue::Variable(variable_name.to_string()),
            // ExprType::Property { property_name, variable } => todo!(),
            // ExprType::Label { labels, variable } => todo!(),
            ExprType::StringLiteral(s) => PropertyValue::String(s.to_string()),
            ExprType::BoolLiteral(b) => PropertyValue::Bool(*b),
            // ExprType::NullLiteral() => todo!(),
            ExprType::IntegerLiteral(i) => PropertyValue::Int64(*i),
            ExprType::DoubleLiteral(d) => PropertyValue::Double((*d).into()),
            ExprType::List(l) => {
                let mut list=Vec::<PropertyValue>::default();
                for expr in &**l{
                    let prop=expr.expr_to_property_value();
                    list.push(prop);
                }
                return PropertyValue::List(Box::new(list));
            }
            // ExprType::MapLiteral(m) => todo!(),
            ExprType::Never() => PropertyValue::Never,
            ExprType::Parameter(p) => PropertyValue::Parameter(p.to_string()),
            _=>panic!("Invalid property type: {:?}",self)
        }
    }
    pub fn get_type(&self)->ExprTypeName{
        return match self{
            ExprType::Variable { variable_name } => ExprTypeName::Variable,
            ExprType::Property { property_name, variable } => ExprTypeName::Property,
            ExprType::Label { labels, variable } => ExprTypeName::Label,
            ExprType::CaseExpr { case_expression, alternatives, else_expression } => ExprTypeName::Case,
            ExprType::Filter(_) => ExprTypeName::Filter,
            ExprType::List(_) => ExprTypeName::List,
            ExprType::ListComprehension(_) => ExprTypeName::ListComprehension,
            ExprType::Function(_) => ExprTypeName::Function,
            ExprType::Math(_) => ExprTypeName::Math,
            ExprType::Parameter(_) => ExprTypeName::Parameter,
            ExprType::StringLiteral(_) => ExprTypeName::StringLiteral,
            ExprType::BoolLiteral(_) => ExprTypeName::BoolLiteral,
            ExprType::NullLiteral() => ExprTypeName::NullLiteral,
            ExprType::IntegerLiteral(_) => ExprTypeName::IntegerLiteral,
            ExprType::DoubleLiteral(_) => ExprTypeName::DoubleLiteral,
            ExprType::MapLiteral(_) => ExprTypeName::MapLiteral,
            ExprType::Never() => ExprTypeName::Never,
        }
    }
}






