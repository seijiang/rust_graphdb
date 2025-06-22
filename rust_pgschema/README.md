# 图数据库导入操作说明
## 执行说明
* 1.在rust_pgschema文件夹下执行`cargo build`
* 2.执行如下命令
    ```
    ./target/debug/antlr_pgschema -c /home/d1/xcj/Rust_cypher/rust_pgschema/test/schema/file.json -v data -d , -o true
    ```
    * 其中-c为配置文件路径,-v为数据最终保存的路径,-d为csv文件分隔符,-o表示是否覆盖原数据(即遇到相同的数据直接停止还是重写)


## 配置文件说明
* 如下,分为schema,vertexs和edges三个部分,
    * schema为schema文件的路径
    * vertexs的每个点有三个属性:type_name(在schema里的type名字),path(csv文件路径),columns(csv文件每列的属性名),header(csv文件头所占行数),primary(主键名字)
    * edges的每条边有四个属性:type_name(在schema里的type名字),path(csv文件路径),columns(csv文件每列的属性名),header(csv文件头所占行数),src_type_name(源点在schema里的type名字),dst_type_name(终点在schema里的type名字)
    ```json
    {
        "schema":"/home/d1/xcj/Rust_cypher/rust_pgschema/test/schema/movie_type.txt", 
        "vertexs":[
        {
            "type_name":"personType",
            "path":"/home/d1/xcj/Rust_cypher/rust_pgschema/test/file/vertex_person.csv",
            "columns":[
                "id","name","born","poster_image"
            ],
            "header":1,
            "primary":"id"
        },
        {
            "type_name":"movieType",
            "path":"/home/d1/xcj/Rust_cypher/rust_pgschema/test/file/vertex_movie.csv",
            "columns":[
                "id","title","tagline","summary","poster_image","duration","rated"
            ],
            "header":1,
            "primary":"id"       
        }],
        "edges":[
        {
            "type_name":"acted_inType",
            "path":"/home/d1/xcj/Rust_cypher/rust_pgschema/test/file/edge_acted_in.csv",
            "columns":[
                "src","dst","role"
            ],
            "header":1,
            "src_type_name":"personType",
            "dst_type_name":"movieType"
        }
        ]
    }
    ```