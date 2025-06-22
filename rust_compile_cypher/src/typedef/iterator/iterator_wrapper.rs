use super::{VertexIterator, LabelVertexIterator};
use crate::typedef::{runtime_context::RuntimeContext, FinalNode};


#[derive(Debug,Clone,PartialEq)]
pub enum IteratorWrapper{
    VertexIterator(VertexIterator),
    LabelVertexIterator(LabelVertexIterator),
    Never,
}

impl Default for IteratorWrapper{
    fn default() -> Self {
        IteratorWrapper::VertexIterator(Default::default())
    }
}

impl IteratorWrapper{
    pub fn is_valid(&self,runtime_context:&mut RuntimeContext)->bool{
        match self{
            IteratorWrapper::VertexIterator(it) => {it.is_valid(runtime_context)},
            IteratorWrapper::LabelVertexIterator(it) => {it.is_valid(runtime_context)},
            IteratorWrapper::Never => {
                return false;
            },
        }
    }
    // pub fn get_node(&self,runtime_context:&mut RuntimeContext)->Option<FinalNode>{
    //     match self{
    //         IteratorWrapper::VertexIterator(it) => {it.get_node(runtime_context)},
    //         IteratorWrapper::LabelVertexIterator(it) => {it.get_node(runtime_context)},
    //         IteratorWrapper::Never => {
    //             return None;
    //         },
    //     }
    // }
    pub fn next(&mut self,runtime_context:&mut RuntimeContext)->bool{
        match self{
            IteratorWrapper::VertexIterator(it) => {it.next(runtime_context)},
            IteratorWrapper::LabelVertexIterator(it) => {it.next(runtime_context)},
            IteratorWrapper::Never => {
                return false;
            },
        }
    }
    pub fn goto(&mut self,runtime_context:&mut RuntimeContext,vid:i64)->bool{
        return match self{
            IteratorWrapper::VertexIterator(it) => {it.goto(vid, runtime_context) },
            IteratorWrapper::LabelVertexIterator(it) => {it.goto(vid, runtime_context)},
            IteratorWrapper::Never => {
               false
            },
        }
    }
    pub fn initialize(&mut self,runtime_context:&mut RuntimeContext)->bool{
        match self{
            IteratorWrapper::VertexIterator(it) => {it.initialize(runtime_context)},
            IteratorWrapper::LabelVertexIterator(it) => {it.initialize(runtime_context)},
            IteratorWrapper::Never => {
                return false;
            },
        }
    }
    pub fn set_curr_node(&mut self,curr_node:&FinalNode){
        match self{
            IteratorWrapper::VertexIterator(it) => {it.curr_node=curr_node.clone() },
            IteratorWrapper::LabelVertexIterator(it) => {it.curr_node=curr_node.clone() },
            IteratorWrapper::Never => {
            },
        }
    }
    pub fn set_cursor_index(&mut self,idx:i32){
        match self{
            IteratorWrapper::VertexIterator(it) => {it.cursor_index=idx as i64 },
            IteratorWrapper::LabelVertexIterator(it) => {it.cursor_index=idx as i64 },
            IteratorWrapper::Never => {
            },
        }
    }
    pub fn set_valid(&mut self,valid:bool){
        match self{
            IteratorWrapper::VertexIterator(it) => {it.valid=valid; },
            IteratorWrapper::LabelVertexIterator(it) => {it.valid=valid;},
            IteratorWrapper::Never => {
            },
        }
    }
    pub fn get_cursor_index(&self)->i64{
        match self{
            IteratorWrapper::VertexIterator(it) => {it.cursor_index},
            IteratorWrapper::LabelVertexIterator(it) => {it.cursor_index },
            IteratorWrapper::Never => { return -1;
            },
        }
    }
    pub fn get_curr_node(&self)->FinalNode{
        match self{
            IteratorWrapper::VertexIterator(it) => {it.curr_node.clone()},
            IteratorWrapper::LabelVertexIterator(it) => { it.curr_node.clone()},
            IteratorWrapper::Never => { todo!()
            },
        }
    }
}