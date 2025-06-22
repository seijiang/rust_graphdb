# Now
* 1.无label的node index seek
* 2.node index seek dynamic
* 3.没有重复边(neo4j保证一个part中没有相同的边)

* 存在的限制:
    * 导入时点边单label
    * compile多属性index不支持?

* 1.index seek对于没有建立索引的查找(导入时添加索引)
* 2.VertexIndexKey{label:String,field_name:String,field_data:String,vid:i64},VertexIndexValue{count:i64,vids:Vec<i64>}(加入field name,删除vid和count?(防止删了麻烦还是不删了))
* 3.index seek的游标序列需要根据执行计划加入(每个点都添加)

* varlen expand?
* 增删改数据库需要更新游标,这需要提交事务并重新生成事务,但目前runtime_context生命周期和事务相同,这样难以更新


* 全部添加索引,schema里的是否索引可以删除    

* graph(对于Vec<BaseNode>,比如personType,它的其中一个BaseNode可以是{labels:[student],properties:[id,name],也可以是{labels:[teacher],properties:[id,name]}}):
    * graph_name
    * Nodes:HashMap{type_name,Node}
        * Node:{type_name,Vec<BaseNode>}
    * Edges:HashMap{type_name,Edge}
        * Edge:{type_name,Vec<BaseEdge>}
            * BaseEdge:{src_type_name,BaseNode,dst_type_name}
                * BaseNode:{labels,properties:HashMap{String,(bool,Type,bool)}}


* lmdb最大key size更改,在/home/xcj/.cargo/registry/src/mirrors.ustc.edu.cn-61ef6e0cd06fb9b8/liblmdb-sys-0.2.2/mdb/libraries/liblmdb/mdb.c更改?

* 对于无label的情况match (n{id:1}) return n;

* 导入时Schema中的Int可以分为Int8,Int16,Int32,Int64

* NodeValue的properties可以改为HashMap{String,String},其余信息可以从schema中获得

* 对于无label的情况match (n{id:1}) return n;
* 多属性查询
```cypher
match (n:User{id:1,login:"Julian"}) return n
```
* node index seek dynamic 
* varlen expand获取游标数量

* 对于match (n:person{datetime:"1992-01-01 11:00:00",date:"1992-01-01"}),datetime和date的处理
* Tugraph中要求cypher输入用字符串的形式
* propertyvalue to expr(date,datetime)

* csv中数据类型
```
    int: r"^-?\d+$"
    float: r"^-?\d+(\.\d+)?$"
    date: r"^\d\d\d\d-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])$"
    datetime: r"^\d\d\d\d-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])\s+([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]$"
    bool: r"^((f|F)(a|A)(l|L)(s|S)(e|E))|((t|T)(r|R)(u|U)(e|E))$"
```

* 多跳查询:比如2到3跳,先对2跳找符合的点,遍历第一条边的迭代器,然后遍历第二条边的迭代器
* node index seek reset
* 多跳查询flag?
* 多跳查询结果不对?
* 对于路径的查询,TuGraph和neo4j最后的结果是迹(即边不重复)

* Union去重处理

* match (n),(m) where n.id=1 or m.id=2 return n,m 放置filter相关

* schema的visitor和cypher的visitor的介绍

* 语法分析的时间比C++长很多
