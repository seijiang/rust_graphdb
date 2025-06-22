# Rust
* 执行计划的某些算子在执行时需要获取获取lmdb数据库的一个迭代器,以all node scan为例
* 1.[OpAllNodeScan](http://222.195.92.204:1480/graph/pgschema/-/blob/master/rust_compile_cypher/src/ops/op_all_node_scan.rs)结构体需要lmdb数据库的迭代器作为它的一个成员
* 2.由于我们对OpAllNodeScan这一系列特征对象实现了as_any方法,这需要self的生命周期为static,于是实现trait Ops时生命周期为static,如下:
    ```rust
    fn as_any(&mut self) -> &mut dyn Any {
        self
    }

    impl Ops for OpAllNodeScan<'static>
    ```
    
* 3.那么要给self的成员iterator赋值,也需要runtime_context为static
    ```rust
    fn initialize(&mut self,runtime_context:&'static RuntimeContext)->OpResult {
        self.op_base.record=Record::new(self.record_length,&self.symbol_table);
        self.op_base.record.values[self.node_record_index]=Entry::Node(self.node.clone());
        self.comsuming=false;
        let mut it_=runtime_context.database.new_cursor().unwrap();
        if it_.to_first().is_err(){
            return OpResult::Depleted;
        }
        self.iterator=VertexIterator::new(it_);
        return OpResult::Consuming;
    }
    ```

* 4.[runtime_context](http://222.195.92.204:1480/graph/pgschema/-/blob/master/rust_compile_cypher/src/typedef/runtime_context.rs)在[main函数](http://222.195.92.204:1480/graph/pgschema/-/blob/master/rust_compile_cypher/src/main.rs)中的初始化如下:
    ```rust
    let env =EnvBuilder::new().open(data_path, 0o777).unwrap();
    let db_handle:DbHandle = env.get_default_db(DbFlags::empty()).unwrap();
    let txn = env.new_transaction().unwrap();
    let db:Database=txn.bind(&db_handle);
    let mut runtime_context=RuntimeContext{ database: db, result_info: execution_plan.result_info.clone() };
    ```
* 编译器报类似这样的错
```
main.rs(68, 1): `env` dropped here while still borrowed
`env` does not live long enough
argument requires that `env` is borrowed for `'static`

main.rs(68, 1): `txn` dropped here while still borrowed
`txn` does not live long enough
argument requires that `txn` is borrowed for `'static`rustcClick for full compiler diagnostic
```
* 现在不知道怎么让runtime_context的生命周期变为static或者说有什么别的解决办法

# Tugraph
* 1.对于类似MATCH (n:person)-[r:acted_in{role:"Morpheus"}]->() RETURN n,r LIMIT 100
    * TuGraph直接忽略了属性过滤器role:"Morpheus"
* 2.TuGraph删除一个点,假设其vid是x,然后添加点时vid不会从x开始,而是把最大的vid+1作为其vid(方便,但是对于经常删除的数据库来说,vid可能会溢出)
