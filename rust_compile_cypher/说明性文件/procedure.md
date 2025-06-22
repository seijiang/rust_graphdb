# procedure 源码阅读
存储过程（Procedure）一组为了完成特定功能的语句集，存储在数据库中，经过第一次编译后再次调用不需要再次编译，用户通过指定存储过程的名字并给出参数（如果该存储过程带有参数）来调用存储过程。


## 主要数据结构
### Procedure
Procedure 的主要成员：
```
//procedure.h line 337
struct Procedure {
    // <name, <index, type>> 
    typedef std::vector<std::pair<std::string, std::pair<int, lgraph::ResultElementType>>> SIG_SPEC; 
    typedef SA_FUNC FUNC; 
    std::string name; 
    FUNC function; //建立存储的函数模板
    SIG_SPEC argument; 
    SIG_SPEC result; //签名验证结果
    bool read_only;     //是否只读，默认true
    bool separate_txn;  //是否在分离事务中，默认false
}
```
Procedure 初始化可以选择是否使用签名。

其中 SA_FUNC 类型是 BuiltinProcedure 类中的成员函数模板
```
typedef std::function<void(RTContext *, const Record *, const VEC_EXPR &, const VEC_STR &,
                           std::vector<Record> *records)>
    SA_FUNC;
```

### ProcedureTable类
ProcedureTable类的主要成员：
```
class ProcedureTable{
    std::unordered_map<std::string, Procedure> ptable_;
    RegisterStandaloneFuncs();
    Procedure *GetProcedure(const std::string &name);
}
```

_ptable 按注册顺序储存 \<Procedure.name, Procedure> 键值对，类初始化时调用 
RegisterStandaloneFuncs()函数， 遍历 global_procedures，将 Procedure 储存进 _ptable。

其中，global_procedures 是储存 Procedure 的数组
```
//procedure.h line 394
static std::vector<Procedure> global_procedures;
```

GetProcedure（）依据 name 获取 Procedure。


### BuiltinProcedure 类
以 db.subgraph 为例

输入参数 vids：list\<vid>  vids是顶点id的列表

从 Runtime Context 的事务中获取顶点迭代器 vit，获取 node 信息，转换成 json 格式（使用 nlohmann）存入 vertices, 再依次遍历顶点的出边，将边转换成json格式存入relationships。最后将子图快照保存至记录。

```
std::vector<nlohmann::json> vertices;
std::vector<nlohmann::json> relationships;
```

nlohmann/json 是一个用于解析json的开源c++库，rust解析json可以使用 <https://github.com/serde-rs/json>

将数据序列化后用lmdb保存，lmdb是基于key-value的数据库
/**
 * A graph stored in kv-store.
 *
 * For each vertex, we first create a PACKED_DATA node, in which the key is the vid and
 * PackType::PACKED_DATA.
 *
 * If the packed data grows too large, we split it into three different nodes: a VERTEX_ONLY
 * node, a IN_EDGE node and a OUT_EDGE node.
 *
 * The VERTEX_ONLY node has vid and PackType::VERTEX_ONLY as the key.
 *
 * The IN_EDGE node has the (vid, PackType::IN_EDGE, lid, src, eid) as key, in which
 * (lid, src, eid) is the LabelId, source VertexId and EdgeId of the last edge stored
 * in each OutEdge node.
 *
 * And OUT_EDGE node has (vid, PackType::OUT_EDGE, lid, dst, eid) as the key.
 *
 * Both IN_EDGE and OUT_EDGE nodes can further be split when their size grows too large. To find
 * the node in which a specific edge resides, search for the node with ClosestKey() and then
 * search for the that key in the edge node.
 */
