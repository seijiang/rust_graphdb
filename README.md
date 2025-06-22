# Summary
* 该仓库致力于使用Rust语言编写cypher语言的编译器，[rust_pgschema](./rust_pgschema/)负责将数据导入图数据库，[rust_compile_cypher](./rust_compile_cypher/)负责执行图查询语言Cypher，并返回查询结果。

## 问题处理
* 1.导入时出现Other(-30781, "MDB_BAD_VALSIZE: Unsupported size of key/DB name/data, or wrong DUPFIXED size")'
    * 找到Rust外部库所在文件夹,在其中liblmdb-sys-0.2.2/mdb/libraries/liblmdb/mdb.c的543行修改511为所需的值(单位为字节),然后删除target文件夹重新编译运行
    ```C
        #define MDB_MAXKEYSIZE	 ((MDB_DEVEL) ? 0 : 511)
    ```