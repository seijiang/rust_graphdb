use crate::typedef::{runtime_context::RuntimeContext, FinalNode, FinalRelationship, EdgeKey};

use super::{InEdgeIterator, OutEdgeIterator};




#[derive(Debug,Clone)]
pub enum EdgeIteratorWrapper{
    InEdgeIterator(InEdgeIterator),
    OutEdgeIterator(OutEdgeIterator),
    Never,
}

impl Default for EdgeIteratorWrapper{
    fn default() -> Self {
        EdgeIteratorWrapper::Never
    }
}

impl EdgeIteratorWrapper{
    pub fn is_valid(&self)->bool{
        match self{
            EdgeIteratorWrapper::InEdgeIterator(it) => {it.is_valid()},
            EdgeIteratorWrapper::OutEdgeIterator(it) => {it.is_valid()},
            EdgeIteratorWrapper::Never => {
                return false;
            },
        }
    }

    pub fn next(&mut self,rt:&mut RuntimeContext)->Option<FinalRelationship>{
        match self{
            EdgeIteratorWrapper::InEdgeIterator(it) => {it.next(rt)},
            EdgeIteratorWrapper::OutEdgeIterator(it) => {it.next(rt)},
            EdgeIteratorWrapper::Never => {
                return None;
            },
        }
    }
    pub fn get_eid(&self)->i64{
        match self{
            EdgeIteratorWrapper::InEdgeIterator(it) => {it.get_eid()},
            EdgeIteratorWrapper::OutEdgeIterator(it) => {it.get_eid()},
            EdgeIteratorWrapper::Never => {
                return -1;
            },
        }
    }
    pub fn get_curr_edge_key(&self)->EdgeKey{
        match self{
            EdgeIteratorWrapper::InEdgeIterator(it) => {it.curr_edge_key.clone()},
            EdgeIteratorWrapper::OutEdgeIterator(it) => {it.curr_edge_key.clone()},
            EdgeIteratorWrapper::Never => {
                return Default::default();
            },
        }
    }
    pub fn get_neighbor(&self)->i64{
        match self{
            EdgeIteratorWrapper::InEdgeIterator(it) => {it.get_neighbor()},
            EdgeIteratorWrapper::OutEdgeIterator(it) => {it.get_neighbor()},
            EdgeIteratorWrapper::Never => {
                return -1;
            },
        }
    }
    pub fn initialize(&mut self,start_id:i64,cursor_index:usize,rt:&mut RuntimeContext)->bool{
        match self{
            EdgeIteratorWrapper::InEdgeIterator(it) => {it.initialize(start_id, cursor_index, rt)},
            EdgeIteratorWrapper::OutEdgeIterator(it) => {it.initialize(start_id, cursor_index, rt)},
            EdgeIteratorWrapper::Never => {
                return false;
            },
        }
    }
}