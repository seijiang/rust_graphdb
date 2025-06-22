
use lmdb_rs::{core::CursorIterator, CursorIter};

use crate::{NodeKey, NodeValue};

use super::op_base::*;

pub struct AllNodeScan<'c>{
    pub record:(NodeKey,NodeValue),
    pub iterator:Box<CursorIterator<'c,CursorIter>>,
}

impl<'c> OpBase for AllNodeScan<'c>{
    fn real_consume(&mut self)->OpResult {
        loop {
			let cursor=self.iterator.next();
			if cursor.is_some() {
				let cursor_value=cursor.unwrap();
				let key=cursor_value.get_key::<Vec<u8>>();
				self.record.0=bincode::deserialize(&key).unwrap();

				let value=cursor_value.get_value::<Vec<u8>>();
				self.record.1=bincode::deserialize(&value).unwrap();
				return OpResult::Ok;
			}else{
				return OpResult::Err;
			}
		}
    }

    fn record(&self)->(NodeKey,NodeValue) {
        self.record.clone()
    }
}