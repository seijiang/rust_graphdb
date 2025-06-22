类似这种
```
(: personType )-[ friendType : Knows & Likes ] - >(: personType  )
```
最终解析的时候,personType会转换成其对应的BaseNodeType,不会存在personType这个名字
导入friendType的csv文件时,需要提供源点和终点的typename,但是对于BaseEdgeType三元组,只知道起点和终点的BaseNodeType
但是BaseNodeType里没有type_name,如果只按BaseNodeType寻找,会出现label和properties均相同,但是NodeTypeName不同
所以说对于label和properties都相同的nodeType,直接认为不会存在这种情况或者说就是相同的?