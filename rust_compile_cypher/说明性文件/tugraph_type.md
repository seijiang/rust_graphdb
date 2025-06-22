# FieldData
* lgraph::FieldData
    ```c++
    FieldType type;

    union {
        bool boolean;
        int8_t int8;
        int16_t int16;
        int32_t int32;
        int64_t int64;
        float sp;
        double dp;
        std::string* buf;
    } data;
    ```

* cypher:FieldData
    ```c++
    enum FieldType {
            SCALAR,
            ARRAY,
        } type;

    ::lgraph::FieldData scalar;
    std::vector<::lgraph::FieldData>* array = nullptr;
    ```

* 可以看到cypher:FieldData是一个lgraph:FieldData或包含多个lgraph:FieldData的Vec,直接合并成以下结构
    ```rust
    pub enum PropertyValue{
        Bool(bool),
        Int8(i8),
        Int16(i16),
        Int32(i32),
        Int64(i64),
        Float(F32),
        Double(F64),
        Date(i32),
        DateTime(i64),
        String(String),
        Blob(String),//二进制
        Variable(String),
        Parameter(String),
        List(Box<Vec<PropertyValue>>),
        Never(),
    }
    ```