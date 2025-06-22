* Primary optional约束
<!-- * 数据导入lmdb数据库,目前问题:导入自定义的结构体,用什么表示key(typeName和primary key?) -->
* 和TuGraph一样写file的json文件,读取其中信息并导入
* 边导入时，使用两端点的类型Type来表示，仅支持已有节点的类型,例如: `(:actorType | movieType)-->()`。而不支持组合类型，如`(:actorType & movieType)-->()`。
* schema中对于open的支持
* 导入边时验证端点id对应实体已导入
* txn.commit()等导入完所有点边再执行?
* max_vid,max_eid相关