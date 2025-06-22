use std::time::{SystemTime, UNIX_EPOCH};
use base64::{Engine, engine::general_purpose};
use eq_float::{F64, F32};
use rand::prelude::*;
use crate::typedef::{runtime_context::RuntimeContext,Record,ArithExprNode,Entry,PropertyValue, EdgeKey, NodeKey, RecordEntryType};
use chrono::{Timelike,Datelike,NaiveDate, NaiveDateTime, Local, format::{DelayedFormat, StrftimeItems}};


pub fn id(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("id argument error");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_node(){
        if !(r.to_node().borrow().iterator.is_valid(runtime_context)){return Entry::default();}
        let vid=r.to_node().borrow_mut().iterator.get_curr_node().vid;
        return Entry::Constant(PropertyValue::Int64(vid));
    }
    else if r.is_relationship(){
        if !(r.to_relationship().borrow().is_valid(runtime_context)){return Entry::default();}
        let eid=r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap().eid;
        return Entry::Constant(PropertyValue::Int64(eid));
    }
    else{
        panic!("invalid argument for id function");
    }
}

pub fn euid(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for euid function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_relationship(){
        if !(r.to_relationship().borrow().is_valid(runtime_context)){return Entry::default();}
        let relp=r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap().clone();
        let eid=EdgeKey{eid:relp.eid,src_key:NodeKey{vid:relp.start_vid},dst_key:NodeKey{vid:relp.neighbor_vid}};
        return Entry::Constant(PropertyValue::String(eid.to_string()));
    }
    else{
        panic!("invalid argument for euid function");
    }
}

pub fn labels(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for label function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_node(){
        if !(r.to_node().borrow().iterator.is_valid(runtime_context)){panic!("label function for node error");}
        let string=format!("{:?}",r.to_node().borrow().iterator.get_curr_node().labels);
        return Entry::Constant(PropertyValue::String(string));
    }
    else if r.is_relationship(){
        if !(r.to_relationship().borrow().iterator.valid){panic!("label function for relp error");}
        let string=format!("{:?}",r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap().labels);
        return Entry::Constant(PropertyValue::String(string));
    }
    else{
        panic!("invalid argument for label function");
    }
}


pub fn end_node(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for endnode function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_relationship(){
        if r.to_relationship().borrow().iterator.valid{
            let dst_vid=r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap().neighbor_vid;
            return Entry::Constant(PropertyValue::Int64(dst_vid));
        }
    }
    panic!("invalid argument for endnode function");
}

pub fn start_node(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for startnode function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_relationship(){
        if r.to_relationship().borrow().iterator.valid{
            let src_vid=r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap().start_vid;
            return Entry::Constant(PropertyValue::Int64(src_vid));
        }
    }
    panic!("invalid argument for startnode function");
}

pub fn properties(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for properties function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_node(){
        if !(r.to_node().borrow().iterator.is_valid(runtime_context)){panic!("label function for node error");}
        let string=format!("{}",r.to_node().borrow().iterator.get_curr_node().print_to_string());
        return Entry::Constant(PropertyValue::String(string));
    }
    else if r.is_relationship(){
        if !(r.to_relationship().borrow().iterator.valid){panic!("label function for relp error");}
        let string=format!("{:?}",r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap());
        return Entry::Constant(PropertyValue::String(string));
    }
    else{
        panic!("invalid argument for properties function");
    }
}

pub fn head(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for head function");}
    let r=args[1].evaluate(runtime_context, record);
    if !r.is_list(){panic!("head function need list");}
    if r.to_constant().to_list().is_empty(){return Entry::default();}
    return Entry::Constant(r.to_constant().to_list()[0].clone());
}

pub fn last(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for last function");}
    let r=args[1].evaluate(runtime_context, record);
    if !r.is_list(){panic!("last function need list");}
    if r.to_constant().to_list().is_empty(){return Entry::default();}
    return Entry::Constant(r.to_constant().to_list().last().unwrap().clone());
}

//constant array的size
pub fn size(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for size function");}
    let r=args[1].evaluate(runtime_context, record);
    if !r.is_list(){panic!("size function need list");}
    let size=r.to_constant().to_list().len() as i64;
    return Entry::Constant(PropertyValue::Int64(size));
}

//constant string的length
pub fn length(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for length function");}
    let r=args[1].evaluate(runtime_context, record);
    if !r.is_String(){panic!("length function need string");}
    let size=r.to_constant().to_string().len() as i64;
    return Entry::Constant(PropertyValue::Int64(size));
}


pub fn prop_keys(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for prop_keys function");}
    let r=args[1].evaluate(runtime_context, record);
    if !r.is_node(){panic!("prop keys need node");}
    if !(r.to_node().borrow().iterator.is_valid(runtime_context)){
        panic!("invalid argument for prop_keys function");
    }
    let mut vec=Vec::<PropertyValue>::default();
    for prop in &r.to_node().borrow().iterator.get_curr_node().properties{
        vec.push(PropertyValue::String(prop.field.clone()));
    }
    return Entry::Constant(PropertyValue::List(Box::new(vec)));
}

//range(start,end)或range(start,end,step),step默认为1
//range(1,5,2)表示从1开始,到5结束,步长为2,返回一个list[1,3,5]
pub fn range(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()<3 || args.len()>4{panic!("invalid argument for range function")}
    let start_entry=args[1].evaluate(runtime_context, record);
    let end_entry=args[2].evaluate(runtime_context, record);
    if !start_entry.is_integer()||!end_entry.is_integer(){panic!("range function need integer");}
    let mut step=1;
    if args.len()==4{
        let step_entry=args[3].evaluate(runtime_context, record);
        if !step_entry.is_integer(){panic!("range function need integer");}
        step=step_entry.to_constant().to_integer();
    }
    let mut start=start_entry.to_constant().to_integer();
    let end=end_entry.to_constant().to_integer();
    let mut vec=Vec::<PropertyValue>::default();
    while(start<=end){
        vec.push(PropertyValue::Int64(start));
        start+=step;
    }
    return Entry::Constant(PropertyValue::List(Box::new(vec)));
}

//有expr[start]和expr[start..end]两种
//with ['Anne', 'John', 'Bill', 'Diane', 'Eve'] AS names RETURN names[1..3]
//会调用subscript函数处理names[1..3],除了func_name外有三个expr,在这里为(names,1,3)
pub fn subscript(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()<3|| args.len()>4{panic!("invalid argument for subscript function")}
    let expr_list=args[1].evaluate(runtime_context, record);
    let start_entry=args[2].evaluate(runtime_context, record);
    if !expr_list.is_list() || !start_entry.is_integer(){panic!("invalid argument for subscript function")}
    let length=expr_list.to_constant().to_list().len();

    if args.len()==3{
        let start=start_entry.to_constant().to_integer();
        if start<0{panic!("subscript need Natural number");}
        if start as usize>=length{panic!("subscript out of range");}
        return Entry::Constant(expr_list.to_constant().to_list()[start as usize].clone());
    }
    else{
        let start=start_entry.to_constant().to_integer();
        let end_entry=args[3].evaluate(runtime_context, record);
        if !end_entry.is_integer(){panic!("invalid argument for subscript function")}
        let end=end_entry.to_constant().to_integer();
        if end<0{panic!("subscript need Natural number");}
        if end as usize>=length{panic!("subscript out of range");}
        let mut vec=Vec::<PropertyValue>::default();
        for i in start..end{
            vec.push(expr_list.to_constant().to_list()[i as usize].clone());
        }
        return Entry::Constant(PropertyValue::List(Box::new(vec)));
    }
}

pub fn abs(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for abs function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        let value=r.to_constant().to_integer();
        return Entry::Constant(PropertyValue::Int64(value.abs()));
    }
    else if r.is_real(){
        let value=r.to_constant().to_real();
        return Entry::Constant(PropertyValue::Double(F64(value.0.abs())));
    }
    panic!("abs function need int or float");
}

pub fn ceil(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for ceil function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        return r;
    }
    else if r.is_real(){
        let value=r.to_constant().to_real();
        return Entry::Constant(PropertyValue::Double(F64(value.0.ceil())));
    }
    panic!("ceil function need int or float");
}

pub fn floor(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for floor function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        return r;
    }
    else if r.is_real(){
        let value=r.to_constant().to_real();
        return Entry::Constant(PropertyValue::Double(F64(value.0.floor())));
    }
    panic!("floor function need int or float");
}

//rand()
pub fn rand(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=1{panic!("invalid argument for rand function");}
    let mut rng = rand::thread_rng();
    return Entry::Constant(PropertyValue::Double(F64(rng.gen())));
}

pub fn round(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for round function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        return r;
    }
    else if r.is_real(){
        let value=r.to_constant().to_real();
        return Entry::Constant(PropertyValue::Double(F64(value.0.round())));
    }
    panic!("round function need int or float");
}

//sign函数,输入大于0为1,输入小于0为-1,输入等于0为0
pub fn sign(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for sign function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        let value=r.to_constant().to_integer().signum() as i8;
        return Entry::Constant(PropertyValue::Int8(value));
    }
    else if r.is_real(){
        let value=r.to_constant().to_real().0.signum() as f32;
        return Entry::Constant(PropertyValue::Float(F32(value)));
    }
    else{panic!("sign function need int or real")}
}

pub fn to_boolean(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for toboolean function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_bool(){
        return r;
    }
    else if r.is_String(){
        let value=r.to_constant().to_string();
        if value.to_ascii_lowercase()=="true"{return Entry::Constant(PropertyValue::Bool(true));}
        else if value.to_ascii_lowercase()=="false"{return Entry::Constant(PropertyValue::Bool(false));}
    }
    panic!("toboolean function need bool or string");
}

pub fn to_float(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for tofloat function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        let value=r.to_constant().to_integer() as f64;
        return Entry::Constant(PropertyValue::Double(F64(value)));
    }
    else if r.is_real(){
        return r;
    }
    else if r.is_String(){
        let value=r.to_constant().to_string().parse::<f64>().expect("invalid argument for tofloat function");
        return Entry::Constant(PropertyValue::Double(F64(value)));
    }
    panic!("tofloat function need int or real or string");
}

pub fn to_string(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for tofloat function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_String(){
        return r;
    }
    else if r.is_integer(){
        let value=r.to_constant().to_integer().to_string();
        return Entry::Constant(PropertyValue::String(value));
    }
    else if r.is_real(){
        let value=r.to_constant().to_real().0.to_string();
        return Entry::Constant(PropertyValue::String(value));
    }
    else if r.is_bool(){
        let value=r.to_constant().to_bool();
        if value{return Entry::Constant(PropertyValue::String("true".to_string()));}
        else{return Entry::Constant(PropertyValue::String("false".to_string()));}
    }
    panic!("tostring function need string or int or real or bool");
}

pub fn to_integer(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for tointeger function");}
    let r=args[1].evaluate(runtime_context, record);
    if r.is_integer(){
        let value=r.to_constant().to_integer() as f64;
        return Entry::Constant(PropertyValue::Double(F64(value)));
    }
    else if r.is_real(){
        return r;
    }
    else if r.is_String(){
        let value=r.to_constant().to_string().parse::<f64>().expect("invalid argument for tofloat function");
        return Entry::Constant(PropertyValue::Double(F64(value)));
    }
    panic!("tointeger function need int or real or string");
}

//可以datetime()获取当前时间或者datetime("2022-01-02 09:09:09")转换成datetime
pub fn datetime(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()>2{panic!("invalid argument for datetime function")}
    if args.len()==1{
        let seconds = Local::now().timestamp();
        let time=NaiveDateTime::from_timestamp_opt(seconds,0).expect("invalid datetime");
        return Entry::Constant(PropertyValue::String(time.to_string()));
    }
    else{
        let r=args[1].evaluate(runtime_context, record);
        if !r.is_String(){panic!("datetime function need string or null");}
        let time=NaiveDateTime::parse_from_str(r.to_constant().to_string(), "%Y-%m-%d %H:%M:%S").expect("invalid datetime");
        return Entry::Constant(PropertyValue::String(time.to_string()));
    }
}

//示例:datetimecomponent(100000000,year)
//表示自1970-01-01 00:00:00过了100000000秒之后是哪年
pub fn datetimecomponent(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=3{panic!("invalid argument for datetimecomponent function")}
    let time_stamp=args[1].evaluate(runtime_context, record);
    let component=args[2].evaluate(runtime_context, record);
    if !time_stamp.is_integer()||!component.is_String(){panic!("datetimecomponent function need int and string");}
    let date_time = NaiveDateTime::from_timestamp_opt(time_stamp.to_constant().to_integer(), 0).expect("invalid datetime");
    let value=match &component.to_constant().to_string().to_ascii_lowercase()[..]{
        "year"=>{date_time.year()}
        "month"=>{date_time.month() as i32}
        "day"=>{date_time.day() as i32}
        "hour"=>{date_time.hour() as i32}
        "minute"=>{date_time.minute() as i32}
        "second"=>{date_time.second() as i32}
        _=>panic!("invalid component for datetimecomponent function")
    };
    return Entry::Constant(PropertyValue::Int32(value));
}

//将base64码转换成blob
pub fn bin(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()!=2{panic!("invalid argument for bin function");}
    let r=args[1].evaluate(runtime_context, record);
    if !r.is_String(){panic!("bin function need string");}
    let blob=general_purpose::STANDARD.decode(r.to_constant().to_string()).expect("base64 decode failed");
    return Entry::Constant(PropertyValue::Blob(blob));
}

//返回第一个非空的值
pub fn coalesce(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    for i in 1..args.len(){
        let r=args[i].evaluate(runtime_context, record);
        if !r.is_constant(){panic!("coalesce function need constant");}
        if *r.to_constant()!=PropertyValue::Never{
            return r;
        }
    }
    return Entry::default();
}

// pub fn native_get_edge_field(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
//     return Entry::default();
// }

//对类似match p=(n)-[r]->(m) return p
//这样需要返回路径的cypher调用该函数
//保证以点-边-点-...-边-点的形式,所以一定为奇数个参数(内置函数,和其他函数不一样,没有distinct)
pub fn to_path(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    if args.len()%2==0{panic!("invalid argument for path")}
    let mut vec_entry=Vec::<PropertyValue>::default();
    for arg in args{
        let r=arg.evaluate(runtime_context, record);
        if r.is_constant(){panic!("path need node or relationship")}
        else if r.is_node(){
            vec_entry.push(PropertyValue::String(r.to_node().borrow().iterator.get_curr_node().print_to_string()));
        }
        else if r.is_relationship(){
            vec_entry.push(PropertyValue::String(r.to_relationship().borrow().iterator.curr_relp.as_ref().unwrap().print_to_string()))
        }
    }
    return Entry::Constant(PropertyValue::List(Box::new(vec_entry)));
}

pub fn to_list(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    let mut res=Vec::<PropertyValue>::default();
    for arg in args{
        let r=arg.evaluate(runtime_context, record);
        if !r.is_constant_but_not_list(){panic!("tolist function need every arg constant and not list")}
        res.push(r.to_constant().clone());
    }
    return Entry::Constant(PropertyValue::List(Box::new(res)));
}

//类似[x IN range(0,10) where x<>3 | x]
//args:x, range(0,10), x<>3, x
pub fn to_list_comprehension(runtime_context:&mut RuntimeContext,record:&Record,args:&mut Vec<ArithExprNode>)->Entry{
    todo!("not implmented list comprehension yet");
    if args.len()!=4{panic!("invalid argument for list_comprehension")}
    let mut vec_entry=Vec::<PropertyValue>::default();
    let mut record_for_lc=Record::new(record.values.len(), &record.symbol_table);
    record_for_lc.values=record.values.clone();
    // let variable=&args[0].to_operand().to_variadic().name;
    let range=&args[1].evaluate(runtime_context, record);
    if !range.is_list(){panic!("list comprehension need range")}
    for range_item in range.to_constant().to_list(){
        record_for_lc.values.push(Entry::Constant(range_item.clone()));
        let v=args[3].evaluate(runtime_context, &record_for_lc);
        vec_entry.push(v.to_constant().clone());
        record_for_lc.values.pop();
    }
    return Entry::Constant(PropertyValue::List(Box::new(vec_entry)));
}