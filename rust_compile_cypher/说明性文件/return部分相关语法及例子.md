# Cypher规则
本文档介绍返回部分最基本的规则和相应例子
## Return
```
//eg：RETURN DISTINCT m
oC_Return : RETURN ( SP? DISTINCT )? SP oC_ReturnBody ;
```
## ReturnBody
```
oC_ReturnBody : oC_ReturnItems ( SP oC_Order )? ( SP oC_Skip )? ( SP oC_Limit )? ;

//eg：RETURN DISTINCT m ORDER BY m.age DESC
oC_Order : ORDER SP BY SP oC_SortItem ( ',' SP? oC_SortItem )* ;
oC_SortItem : oC_Expression ( SP? ( ASCENDING | ASC | DESCENDING | DESC ) )? ;

//eg：RETURN DISTINCT m SKIP 2
oC_Skip : L_SKIP SP oC_Expression ;

//eg：RETURN DISTINCT m limit 2
oC_Limit : LIMIT SP oC_Expression ;
```
## ReturnItems 
```
//eg：RETURN m,n,k
oC_ReturnItems : ( '*' ( SP? ',' SP? oC_ReturnItem )* )
               | ( oC_ReturnItem ( SP? ',' SP? oC_ReturnItem )* )
               ;
```
## ReturnItem
```
//eg：RETURN m.age as age
//eg：RETURN m
oC_ReturnItem : ( oC_Expression SP AS SP oC_Variable )
              | oC_Expression
              ;
```
## Expression
```
oC_Expression : oC_OrExpression ;
//eg：RETURN m or n
oC_OrExpression : oC_XorExpression ( SP OR SP oC_XorExpression )* ;

//eg：RETURN m xor k or n
oC_XorExpression : oC_AndExpression ( SP XOR SP oC_AndExpression )* ;

//eg：RETURN m and l xor k or n
oC_AndExpression : oC_NotExpression ( SP AND SP oC_NotExpression )* ;

//eg：RETURN not m and l xor k or n
oC_NotExpression : ( NOT SP? )* oC_ComparisonExpression ;

//eg：RETURN m<n
oC_ComparisonExpression : oC_AddOrSubtractExpression ( SP? oC_PartialComparisonExpression )* ;

oC_PartialComparisonExpression : ( '=' SP? oC_AddOrSubtractExpression )
                               | ( '<>' SP? oC_AddOrSubtractExpression )
                               | ( '<' SP? oC_AddOrSubtractExpression )
                               | ( '>' SP? oC_AddOrSubtractExpression )
                               | ( '<=' SP? oC_AddOrSubtractExpression )
                               | ( '>=' SP? oC_AddOrSubtractExpression )
                               ;

//eg：RETURN m+n
oC_AddOrSubtractExpression : oC_MultiplyDivideModuloExpression ( ( SP? '+' SP? oC_MultiplyDivideModuloExpression ) | ( SP? '-' SP? oC_MultiplyDivideModuloExpression ) )* ;

//eg：RETURN m*2+n
oC_MultiplyDivideModuloExpression : oC_PowerOfExpression ( ( SP? '*' SP? oC_PowerOfExpression ) | ( SP? '/' SP? oC_PowerOfExpression ) | ( SP? '%' SP? oC_PowerOfExpression ) )* ;

//eg：RETURN m^4*2
oC_PowerOfExpression : oC_UnaryAddOrSubtractExpression ( SP? '^' SP? oC_UnaryAddOrSubtractExpression )* ;

//eg：RETURN +m^4*2  
oC_UnaryAddOrSubtractExpression : ( ( '+' | '-' ) SP? )* oC_StringListNullOperatorExpression ;

//eg：RETURN +m^4*2 
oC_StringListNullOperatorExpression : oC_PropertyOrLabelsExpression ( oC_StringOperatorExpression | oC_ListOperatorExpression | oC_NullOperatorExpression )* ;

//eg：RETURN m.name
//eg：RETURN m.name:movie
oC_PropertyOrLabelsExpression : oC_Atom ( SP? oC_PropertyLookup )* ( SP? oC_NodeLabels )? ;

//eg：RETURN m.name:movie :china
oC_NodeLabels : oC_NodeLabel ( SP? oC_NodeLabel )* ;
oC_NodeLabel : ':' SP? oC_LabelName ;
oC_LabelName : oC_SchemaName ;
oC_SchemaName : oC_SymbolicName
              | oC_ReservedWord
              ;

//eg：RETURN +m.name ends with "mike" ^4*2
//eg：RETURN +m.name ends with "mike" ^4*2
//eg：RETURN +m.name contains "mike" ^4*2
//eg：RETURN +m.name regexp [ABC] ^4*2
oC_StringOperatorExpression : ( ( SP STARTS SP WITH ) | ( SP ENDS SP WITH ) | ( SP CONTAINS ) | ( SP REGEXP ) ) SP? oC_PropertyOrLabelsExpression ;

//eg：RETURN m.name:movie in n.day:actor
//eg：RETURN m.name:movie [2]
//eg：RETURN m.name:movie [2..3]
oC_ListOperatorExpression : ( SP IN SP? oC_PropertyOrLabelsExpression )
                          | ( SP? '[' oC_Expression ']' )
                          | ( SP? '[' oC_Expression? '..' oC_Expression? ']' )
                          ;

//eg：RETURN m.name:movie [2..3] is null
//eg：RETURN m.name:movie [2..3] is not null
oC_NullOperatorExpression : ( SP IS SP NULL_ )
                          | ( SP IS SP NOT SP NULL_ )
                          ;
```
- 思想：优先级高的规则在最低层，通过嵌套规则实现表达式优先级

## PropertyLookup
```
//eg：RETURN m.name
//eg：RETURN m.ALL
oC_PropertyLookup : '.' SP? ( oC_PropertyKeyName ) ;
oC_PropertyKeyName : oC_SchemaName ;
oC_SchemaName : oC_SymbolicName
              | oC_ReservedWord
              ;
```

## Atom
```
oC_Atom : oC_Literal
        | oC_Parameter
        | oC_CaseExpression
        | ( COUNT SP? '(' SP? '*' SP? ')' )    //eg：RETURN COUNT(*)
        | oC_ListComprehension
        | oC_PatternComprehension
        | ( ALL SP? '(' SP? oC_FilterExpression SP? ')' )    //eg：RETURN ALL ( m in [3,2,1] )
        | ( ANY SP? '(' SP? oC_FilterExpression SP? ')' )   //eg：RETURN ANY ( m in [3,2,1] )
        | ( NONE SP? '(' SP? oC_FilterExpression SP? ')' )   //eg：RETURN NONE ( m in [3,2,1] )
        | ( SINGLE SP? '(' SP? oC_FilterExpression SP? ')' )   //eg：RETURN SINGLE ( m in [3,2,1] )
        | oC_RelationshipsPattern    //eg：RETURN m:movie
        | oC_ParenthesizedExpression    //eg：RETURN (m:movie)
        | oC_FunctionInvocation    //eg：RETURN foo(m,n)
        | oC_Variable    
        ;
```
- 原子包含字面量、变量、参数等
## Parameter
```
//eg：RETURN $m
//eg：RETURN $0
//eg：RETURN $12
oC_Parameter : '$' ( oC_SymbolicName | DecimalInteger ) ;
DecimalInteger : ZeroDigit
                  | ( NonZeroDigit ( Digit )* )
                  ;
NonZeroDigit : NonZeroOctDigit
                | '8'
                | '9'
                ;
Digit : ZeroDigit
         | NonZeroDigit
         ;
```
## Literal
```
oC_Literal : oC_NumberLiteral    //eg：RETURN 2
           | StringLiteral    //eg：RETURN "name"
           | oC_BooleanLiteral    //eg：RETURN false
           | NULL_    //eg：RETURN null
           | oC_MapLiteral    //eg：RETURN {age:12,name:"mike"}
           | oC_ListLiteral    //eg：RETURN [1,"name"]
           ;
```

## Variable
```
oC_Variable : oC_SymbolicName ;

oC_SymbolicName : UnescapedSymbolicName
                | EscapedSymbolicName
                | HexLetter
                | COUNT
                | FILTER
                | EXTRACT
                | ANY
                | NONE
                | SINGLE
                ;
```
- 变量由符号名称组成

## CaseExpression
```
//eg：RETURN CASE WHEN 1<2 THEN 1 WHEN 3<4 THEN 2 ELSE 3 END
//eg：RETURN CASE m.name  WHEN 1<2 THEN 1 ELSE 3 END
oC_CaseExpression : ( ( CASE ( SP? oC_CaseAlternatives )+ ) | ( CASE SP? oC_Expression ( SP? oC_CaseAlternatives )+ ) ) ( SP? ELSE SP? oC_Expression )? SP? END ;
oC_CaseAlternatives : WHEN SP? oC_Expression SP? THEN SP? oC_Expression ;
```
## ListComprehension
```
//eg：RETURN [m in [3,2,1] | 2*m ]
oC_ListComprehension : '[' SP? oC_FilterExpression ( SP? '|' SP? oC_Expression )? SP? ']' ;
oC_FilterExpression : oC_IdInColl ( SP? oC_Where )? ;
oC_IdInColl : oC_Variable SP IN SP oC_Expression ;
```
## PatternComprehension
```
//eg：RETURN [ (m)-[r]->(n) | m  ]
oC_PatternComprehension : '[' SP? ( oC_Variable SP? '=' SP? )? oC_RelationshipsPattern SP? ( WHERE SP? oC_Expression SP? )? '|' SP? oC_Expression SP? ']' ;
oC_RelationshipsPattern : oC_NodePattern ( SP? oC_PatternElementChain )+ ;
oC_NodePattern : '(' SP? ( oC_Variable SP? )? ( oC_NodeLabels SP? )? ( oC_Properties SP? )? ')' ;
oC_PatternElementChain : oC_RelationshipPattern SP? oC_NodePattern ;
```
