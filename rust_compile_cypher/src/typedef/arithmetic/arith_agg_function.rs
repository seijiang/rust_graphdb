use std::collections::HashSet;

use eq_float::F64;
use dyn_clone::DynClone;
use crate::typedef::{ArithExprNode, Entry, ArithOpAggFunc, PropertyValue, RecordEntryType,FinalEntry};

#[derive(Default,Debug,Clone)]
//key就是non_aggregated部分
pub struct Group{
    pub key:Vec<FinalEntry>,
    pub arith_exprs:Vec<ArithExprNode>,
}

// #[derive(DynClone)]
pub trait AggregateFunction:DynClone{
    fn step(&mut self,args:Vec<Entry>);
    fn reduce(&mut self)->Entry;
}
dyn_clone::clone_trait_object!(AggregateFunction);

#[derive(Default,Debug,Clone)]
pub struct MaxFunc{
    pub max:Option<F64>,
}

impl AggregateFunction for MaxFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            if self.max.is_none(){self.max=Some(value);}
            else if value>self.max.unwrap(){self.max=Some(value);}
        }
    }
    fn reduce(&mut self)->Entry{
        if self.max.is_none(){return Entry::default();}
        return Entry::Constant(PropertyValue::Double(self.max.unwrap()));
    }
}

#[derive(Default,Debug,Clone)]
pub struct MinFunc{
    pub min:Option<F64>,
}

impl AggregateFunction for MinFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            if self.min.is_none(){self.min=Some(value);}
            else if value<self.min.unwrap(){self.min=Some(value);}
        }
    }
    fn reduce(&mut self)->Entry{
        if self.min.is_none(){return Entry::default();}
        return Entry::Constant(PropertyValue::Double(self.min.unwrap()));
    }
}

#[derive(Default,Debug,Clone)]
pub struct SumFunc{
    pub sum:F64,
}

impl AggregateFunction for SumFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            self.sum.0+=value.0;
        }
    }
    fn reduce(&mut self)->Entry {
        let value=format!("{:.10}",self.sum.0).parse::<f64>().unwrap();
        return Entry::Constant(PropertyValue::Double(F64(value)));
    }
}

//avg(n1,n2,...)相当于sum(n1,n2,...)/(元素个数*group中元素的个数)
#[derive(Default,Debug,Clone)]
pub struct AvgFunc{
    pub sum:F64,
    pub num:i64,
}

impl AggregateFunction for AvgFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            self.sum.0+=value.0;
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        if self.num>0{
            let mut value=self.sum.0/(self.num as f64);
            value=format!("{:.10}",value).parse::<f64>().unwrap();
            return Entry::Constant(PropertyValue::Double(F64(value)));}
        else {return Entry::Constant(PropertyValue::Double(F64(0.0)));}
    }
}

#[derive(Default,Debug,Clone)]
pub struct CountFunc{
    pub num:i64,
}

impl AggregateFunction for CountFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        return Entry::Constant(PropertyValue::Int64(self.num));
    }
}

#[derive(Default,Debug,Clone)]
pub struct CollectFunc{
    pub set:HashSet<String>,//在distinct为true时使用
    pub result:Vec<PropertyValue>,
}

impl AggregateFunction for CollectFunc{
    fn step(&mut self,args:Vec<Entry>) {
        if !(args.len()==2&&args[1].get_type()==RecordEntryType::Constant){panic!("invalid argument for collect function")};
        let distinct=args[0].to_constant().to_bool();
        for i in 1..args.len(){
            if !args[i].to_constant().is_nul(){
                if distinct{
                    if self.set.insert(args[i].to_constant().print_to_string())==false{
                        continue;
                    };
                }
                if args[i].to_constant().is_list(){
                    self.result.push(PropertyValue::String(args[i].to_constant().print_to_string()));
                }
                else{
                    self.result.push(args[i].to_constant().clone());
                }
            }
        }
    }
    fn reduce(&mut self)->Entry {
        let result=Entry::Constant(PropertyValue::List(Box::new(self.result.clone())));
        self.result.clear();
        self.set.clear();
        return result;
    }
}

//连续形式,总共N个元素,百分位为p
//首先获取排名RN = P*(N-1)
//最终结果是CRN=ceil(RN)和FRN=floor(RN)的线性插值
//即(v_C-v_F)*(RN-FRN)+v_F
#[derive(Default,Debug,Clone)]
pub struct PercentilecontFunc{
    pub values:Vec<F64>,
    pub num:i64,
    pub percentile:f64
}

impl AggregateFunction for PercentilecontFunc{
    fn step(&mut self,args:Vec<Entry>) {
        let length=args.len();
        if length<=2{panic!("invalid argument for percentileDisc function");}
        if !args[length-1].is_integer()&&!args[length-1].is_real(){panic!("percentileDisc function last element need number between 0 and 1");}
        if args[length-1].is_integer(){
            self.percentile=args[length-1].to_constant().to_integer() as f64;
        }
        else{
            self.percentile=args[length-1].to_constant().to_real().0;
        }
        for i in 1..(length-1){
            let value=args[i].entry_to_double();
            self.values.push(value);
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        self.values.sort();
        let rn=self.percentile*((self.num-1) as f64);
        let floor_value=self.values[rn.floor() as usize].0;
        let ceil_value=self.values[rn.ceil() as usize].0;
        let mut value=(ceil_value-floor_value)*(rn-rn.floor())+floor_value;
        value=format!("{:.10}",value).parse::<f64>().unwrap();

        // println!("agg:{},{},{},{},{}",ceil_value-floor_value,rn-(rn.floor() as f64),rn,rn.floor(),floor_value);
        return Entry::Constant(PropertyValue::Double(F64(value)));
    }
}

//离散形式,返回一列元素升序排列后在其中的大小排名占比为p的元素
//比如有13个元素,p为0.3,13*3=3.9,那么要找排名第[3.9]+1=4的
//如果是10个元素,p为0.4,10*0.4=4,那么找排名第4的
//即最小的大于等于元素个数*p的排名所对应的值
#[derive(Default,Debug,Clone)]
pub struct PercentilediscFunc{
    pub values:Vec<F64>,
    pub num:i64,
    pub percentile:f64,
}

impl AggregateFunction for PercentilediscFunc{
    fn step(&mut self,args:Vec<Entry>) {
        let length=args.len();
        if length<=2{panic!("invalid argument for percentileDisc function");}
        if !args[length-1].is_integer()&&!args[length-1].is_real(){panic!("percentileDisc function last element need number between 0 and 1");}
        if args[length-1].is_integer(){
            self.percentile=args[length-1].to_constant().to_integer() as f64;
        }
        else{
            self.percentile=args[length-1].to_constant().to_real().0;
        }
        for i in 1..(length-1){
            let value=args[i].entry_to_double();
            self.values.push(value);
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        self.values.sort();
        if self.percentile>0.0{
            let index=((self.percentile*(self.num as f64)).ceil()-1.0) as usize;
            return Entry::Constant(PropertyValue::Double(self.values[index]));
        }
        else{
            return Entry::Constant(PropertyValue::Double(self.values[0]));
        }
        // if self.num>0{return Entry::Constant(PropertyValue::Double(F64(self.sum.0/(self.num as f64))));}
        // else {return Entry::Constant(PropertyValue::Double(F64(0.0)));}
    }
}

//样本标准偏差,除以(n-1)
#[derive(Default,Debug,Clone)]
pub struct StdevFunc{
    pub square_sum:f64,
    pub sum:f64,
    pub num:i64,
}

impl AggregateFunction for StdevFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            self.square_sum+=value.0*value.0;
            self.sum+=value.0;
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        if self.num>0{
            let avg=self.sum/(self.num as f64);
            let num=self.num as f64;
            let mut value=((self.square_sum-2.0*avg*self.sum+num*avg*avg)/(num-1.0)).sqrt();
            value=format!("{:.10}",value).parse::<f64>().unwrap();
            return Entry::Constant(PropertyValue::Double(F64(value)));
        }
        else {return Entry::Constant(PropertyValue::Double(F64(0.0)));}
    }
}

//总体标准偏差,除以n
#[derive(Default,Debug,Clone)]
pub struct StdevpFunc{
    pub square_sum:f64,
    pub sum:f64,
    pub num:i64,
}

impl AggregateFunction for StdevpFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            self.square_sum+=value.0*value.0;
            self.sum+=value.0;
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        if self.num>0{
            let avg=self.sum/(self.num as f64);
            let num=self.num as f64;
            let mut value=((self.square_sum-2.0*avg*self.sum+num*avg*avg)/num).sqrt();
            value=format!("{:.10}",value).parse::<f64>().unwrap();
            return Entry::Constant(PropertyValue::Double(F64(value)));
        }
        else {return Entry::Constant(PropertyValue::Double(F64(0.0)));}
    }
}

//样本方差
#[derive(Default,Debug,Clone)]
pub struct VarianceFunc{
    pub square_sum:f64,
    pub sum:f64,
    pub num:i64,
}

impl AggregateFunction for VarianceFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            self.square_sum+=value.0*value.0;
            self.sum+=value.0;
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        if self.num>0{
            let avg=self.sum/(self.num as f64);
            let num=self.num as f64;
            let mut value=((self.square_sum-2.0*avg*self.sum+num*avg*avg)/(num-1.0));
            value=format!("{:.10}",value).parse::<f64>().unwrap();
            return Entry::Constant(PropertyValue::Double(F64(value)));
        }
        else {return Entry::Constant(PropertyValue::Double(F64(0.0)));}
    }
}

//总体方差
#[derive(Default,Debug,Clone)]
pub struct VariancepFunc{
    pub square_sum:f64,
    pub sum:f64,
    pub num:i64,
}

impl AggregateFunction for VariancepFunc{
    fn step(&mut self,args:Vec<Entry>) {
        assert!(args.len()>1);
        for i in 1..args.len(){
            let value=args[i].entry_to_double();
            self.square_sum+=value.0*value.0;
            self.sum+=value.0;
            self.num+=1;
        }
    }
    fn reduce(&mut self)->Entry {
        if self.num>0{
            let avg=self.sum/(self.num as f64);
            let num=self.num as f64;
            let mut value=((self.square_sum-2.0*avg*self.sum+num*avg*avg)/num);
            value=format!("{:.10}",value).parse::<f64>().unwrap();
            return Entry::Constant(PropertyValue::Double(F64(value)));
        }
        else {return Entry::Constant(PropertyValue::Double(F64(0.0)));}
    }
}