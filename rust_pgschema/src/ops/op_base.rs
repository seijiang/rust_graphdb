use crate::{NodeKey, NodeValue};


pub trait OpBase{
    fn real_consume(&mut self)->OpResult;
    fn record(&self)->(NodeKey,NodeValue);
}

pub enum OpResult{
    Ok=1,
    Err=2,
}