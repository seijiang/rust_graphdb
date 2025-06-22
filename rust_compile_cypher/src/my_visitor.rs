use antlr_rust::{tree::{ParseTreeVisitorCompat,Visitable,VisitChildren,ParseTree, Tree}, parser_rule_context::RuleContextExt, parser::ParserNodeType, recognizer::VERSION_MINOR};
use lmdb_rs::{EnvBuilder, DbFlags, Transaction, DbHandle, Database};
use crate::{grammar::{cypherparser::*, CypherVisitorCompat}, typedef::{Validator, schema::{self, SchemaGraph}, VarLenHelper}};
use std::{collections::{HashMap, HashSet}, default::{self, }, rc::Rc, result, f32::consts::E, vec};
use crate::typedef::{expression::*,pattern_graph::*,arithmetic_expression::*,clause::*,filter::*,symbol_table::*};
use std::time::{SystemTime, UNIX_EPOCH};

//todo:完善符号表

//图中的最大跳数
const MAX_HOP:i64=20;

// //符号表中序号
// static mut SYMBOL_IDX:i64=0;

// static mut CURRENT_QUERY:usize=0;

// static mut CURRENT_PART:usize=0;
#[derive(Debug,Clone)]
pub enum VisitorReturnType {
    StringLiteral{str:String},
    Expr(ExprType),
	CasePairExpr(ExprType,ExprType),
    Labels(Vec<String>),
    SortItem(SortItem),
    ReturnItems(Vec<ReturnItem>),
    SortItems(Vec<SortItem>),
    ProjectionBody(ProjectionBody),
    SetItem(SetItem),
    ReturnItem{return_item:Box<ReturnItem>},
    RelationshipDetail(RelationshipDetail),
    RelationshipPattern(RelationshipPattern),
    PatternElementChain(PatternElementChain),
    NodePattern(NodePattern),
    PatternPart(PatternPart),
    Pattern(Vec<PatternPart>),
    ProcedureInvocation(ProcedureInvocation),
    YieldItems(Vec<String>),
    RangeLiteral((i64,i64)),
	PartialComparisonExpression(PartialComparisonExpression),
	StringPredicateExpression(StringPredicateExpression),
	Never(),
}
impl Default for VisitorReturnType {
    fn default() -> Self { VisitorReturnType::Never() }
}

impl VisitorReturnType{
	pub fn to_expr(&self)->&ExprType{
		if let VisitorReturnType::Expr(e)=self{
			return e;
		}
		else{panic!("not ExprType");}
	}
	pub fn to_labels(&self)->&Vec<String>{
		if let VisitorReturnType::Labels(l)=self{
			return l;
		}
		else{panic!("not Labels");}
	}
	pub fn to_return_items(&self)->&Vec<ReturnItem>{
		if let VisitorReturnType::ReturnItems(r)=self{
			return r;
		}
		else{panic!("not ReturnItems");}
	}
	pub fn to_string_literal(&self)->&String{
		if let VisitorReturnType::StringLiteral { str }=self{
			return str;
		}
		else{panic!("not String")}
	}
}

//自定义Visitor
#[derive(Default,Debug)]
pub struct MyVisitor{
    pub ret:VisitorReturnType,
	pub lmdb_data_path:String,
	pub regular_query:RegularQuery,
	pub current_query:usize,
	pub current_part:usize,
	pub with_carry:Vec<(String,SymbolNodeType)>,
	pub symbol_idx:usize,
	pub anonymous_idx:usize,
	pub curr_part_id:i64,//指示当前是第几个part,是在整个query下的part,不是在单个single_query下的part
	pub curr_clause_type:usize,
	pub curr_node_pattern:NodePattern,
}

impl MyVisitor {
	//若有符号则直接返回，否则插入符号
	//todo:考虑实际场景，根据需要优化插入逻辑
	pub fn add_symbol(&mut self,symbol:String,_type:SymbolNodeType,scope:SymbolNodeScope)->bool{
		if(self.inclause(ClauseType::RETURN)||(self.inclause(ClauseType::WHERE) && !symbol.is_empty() && (symbol.as_bytes()[0] as char!='$')))
		{return false;}
		if(self.inclause(ClauseType::WITH)){self.with_carry.push((symbol.clone(),_type.clone()));}

		let symbol_table=&mut self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table;
		if symbol_table.symbols.contains_key(&symbol){
			return false;
		}else{
			let symbol_node=SymbolNode::new(self.symbol_idx,_type,scope);
			symbol_table.symbols.insert(symbol,symbol_node);
			self.symbol_idx+=1;
			return true;
		}
	}

	//分别为边或点获取匿名变量名
	pub fn gen_anonymous(&mut self,is_node:bool)->String{
		let mut name=String::from("anonymous");
		unsafe{
			if is_node{
				name=name+"N"+&self.anonymous_idx.to_string();
			} else{
				name=name+"E"+&self.anonymous_idx.to_string();
			}
			self.anonymous_idx+=1;
		}
		return name;
	}
	pub fn is_variable_defined(&mut self,var:String)->bool{
		if(var.is_empty()){return true;}
		return self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.symbols.contains_key(&var);
	}

	pub fn inclause(&mut self,clause_type:ClauseType)->bool{
		let clause_type_u:usize=clause_type.into();
		let now_type_u:usize=self.curr_clause_type;
		clause_type_u&now_type_u!=0
	}

	pub fn enterclause(&mut self,clause_type:ClauseType){
		let clause_type_u:usize=clause_type.into();
		let now_type_u:usize=self.curr_clause_type;
		self.curr_clause_type=clause_type_u|now_type_u;
	}

	pub fn leaveclause(&mut self,clause_type:ClauseType){
		let clause_type_u:usize=clause_type.into();
		let now_type_u:usize=self.curr_clause_type;
		self.curr_clause_type=(!clause_type_u)&now_type_u;
	}
}

//为MyVisitor实现ParseTreeVisitorCompat特性，其是CypherVisitorCompat特性的约束
impl<'input> ParseTreeVisitorCompat<'input> for MyVisitor{
    type Node =CypherParserContextType;
    type Return =VisitorReturnType;
    fn temp_result(&mut self) -> &mut Self::Return {
        &mut self.ret
    }
    //重载visit_children方法,用作测试
    fn visit_children<'node>(
        &mut self,
        node: &<Self::Node as ParserNodeType<'node>>::Type,
    ) -> Self::Return {
        let mut result = Self::Return::default();
        for node in node.get_children() {
            if !self.should_visit_next_child(&*node, &result) {
                break;
            }
            let child_result = self.visit(&*node);
            result = self.aggregate_results(result, child_result);
        }
        return result;
    }
}

//重写带返回值的visit方法
impl<'input> CypherVisitorCompat<'input> for MyVisitor{
    /**
	 * Visit a parse tree produced by {@link CypherParser#oC_Cypher}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Cypher(&mut self, ctx: &OC_CypherContext<'input>) -> Self::Return {
			self.visit_children(ctx);

			println!("{:?}",&self.regular_query);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Statement}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Statement(&mut self, ctx: &OC_StatementContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Query}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Query(&mut self, ctx: &OC_QueryContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RegularQuery}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RegularQuery(&mut self, ctx: &OC_RegularQueryContext<'input>) -> Self::Return {
			let unions=ctx.oC_Union_all();
			let query_num=unions.len()+1;
			
			let temp:SingleQuery=Default::default();
			self.regular_query.single_querys.resize(query_num,temp);

			self.curr_part_id=0;
			self.visit(&*ctx.oC_SingleQuery().unwrap());
			//目前Union和Union All一样处理
			//Union需要对结果去重
			//Union All就是简单的合并
			//Union和Union All不能混合使用
			let mut is_union_all=-1;//-1为初始状态,0为Union,1为Union All,需要保证不会既有0又有1
			for union in unions {
				if union.ALL().is_none(){
					if is_union_all==1{panic!("Union and Union All cannot be used mixedly")}
					else{is_union_all=0;}
				}
				else{
					if is_union_all==0{panic!("Union and Union All cannot be used mixedly")}
					else{is_union_all=1;}
				}
				self.current_query+=1;
				self.current_part=0;
				self.curr_part_id+=1;
				self.symbol_idx=0;
				self.visit(&*union);
			}
			self.regular_query.is_union_all=is_union_all==1;
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Union}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Union(&mut self, ctx: &OC_UnionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_SingleQuery}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_SingleQuery(&mut self, ctx: &OC_SingleQueryContext<'input>) -> Self::Return {
			let temp:QueryPart=Default::default();
			let mut part_num:usize=1;
			if ctx.oC_SinglePartQuery().is_some(){
				self.regular_query.single_querys[self.current_query].query_parts.resize(1,temp);
				self.regular_query.single_querys[self.current_query].query_parts[0].symbol_table.symbol_table_id=self.curr_part_id;
			}else{
				part_num=ctx.oC_MultiPartQuery().unwrap().oC_With_all().len()+1;
				self.regular_query.single_querys[self.current_query].query_parts.resize(part_num,temp);
				self.regular_query.single_querys[self.current_query].query_parts[0].symbol_table.symbol_table_id=self.curr_part_id;
			}
			let visitor_return=self.visit_children(ctx);
			//构建pattern graph
			if ctx.oC_SinglePartQuery().is_some(){
				self.regular_query.single_querys[self.current_query].query_parts[0].build_pattern_graph();
			}else{
				for i in 0..part_num{
					self.regular_query.single_querys[self.current_query].query_parts[i].build_pattern_graph();
				}
			}
			return visitor_return;
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_SinglePartQuery}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_SinglePartQuery(&mut self, ctx: &OC_SinglePartQueryContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_MultiPartQuery}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_MultiPartQuery(&mut self, ctx: &OC_MultiPartQueryContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_UpdatingClause}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_UpdatingClause(&mut self, ctx: &OC_UpdatingClauseContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ReadingClause}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ReadingClause(&mut self, ctx: &OC_ReadingClauseContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Match}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Match(&mut self, ctx: &OC_MatchContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::MATCH);
			let mut match_clause:MatchClause=Default::default();
			if ctx.OPTIONAL().is_some(){
				match_clause.is_optional=true;
			}
			let vrt_pattern=self.visit(&*ctx.oC_Pattern().unwrap());
			if ctx.oC_Where().is_some(){
				let where_expr_return=self.visit(&*ctx.oC_Where().unwrap());
				if let VisitorReturnType::Expr(e)=where_expr_return{
					match_clause.where_expr=e;
				}
			}
			//symbol_table添加named_paths,创建pattern_graph
			if let VisitorReturnType::Pattern(pattern)=vrt_pattern{
				match_clause.patterns=pattern.clone();
				for pattern_part in pattern{
					let node_pattern=pattern_part.node_pattern;
					let pattern_element_chains=pattern_part.pattern_element_chains;
					//symbol_table添加named_paths
					let variable=pattern_part.path_variable;
					let pattern_element=PatternElement{node_pattern:node_pattern.clone(),pattern_element_chains:pattern_element_chains.clone()};
					if !variable.is_empty(){
						self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.named_paths.insert(variable, Box::new(pattern_element.clone()));
					}
				}
			}
		
			let clause=Clause::MatchClause(match_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			//todo:WHERE的地方暂未处理
			self.leaveclause(ClauseType::MATCH);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Unwind}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Unwind(&mut self, ctx: &OC_UnwindContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::UNWIND);
			let expression_return=self.visit(&*ctx.oC_Expression().unwrap());
			let variable_return=self.visit(&*ctx.oC_Variable().unwrap());
			let mut expression:ExprType=ExprType::default();
			let mut variable:String=String::default();
			if let VisitorReturnType::Expr(e)=expression_return{
				expression=e;
			}
			if let VisitorReturnType::StringLiteral { str }=variable_return{
				variable=str;
			}
			let mut var_scope=SymbolNodeScope::Local;

			if let ExprType::Variable { variable_name }=&expression{
				let alias_id_map=&self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.symbols;
				if(alias_id_map.contains_key(variable_name))
				{
					let symbol_node:SymbolNode=alias_id_map.get(variable_name).unwrap().clone();
					if(symbol_node.scope==SymbolNodeScope::Argument)
					{
						var_scope=SymbolNodeScope::DerivedArgument;
					}
				}
			}
			self.add_symbol(variable.clone(), SymbolNodeType::Constant, var_scope);
			let unwind_clause=UnwindClause{expression:expression.clone(),variable:variable.clone()};
			let clause=Clause::UnwindClause(unwind_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::UNWIND);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Merge}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Merge(&mut self, ctx: &OC_MergeContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::MERGE);
			let mut pattern_part=PatternPart::default();
			let mut match_items=Vec::<SetItem>::default();
			let mut create_items=Vec::<SetItem>::default();
			let pattern_part_return=self.visit(&*ctx.oC_PatternPart().unwrap());
			if let VisitorReturnType::PatternPart(p)=pattern_part_return{
				pattern_part=p.clone();
			}
			for action in ctx.oC_MergeAction_all(){
				let mut item=SetItem::default();
				for set_item in action.oC_Set().unwrap().oC_SetItem_all(){
					let item_return=self.visit(&*set_item);
					if let VisitorReturnType::SetItem(s)=item_return{
						item=s;
					}
					if(action.MATCH().is_some()){
						match_items.push(item.clone());
					}
					if(action.CREATE().is_some()){
						create_items.push(item.clone());
					}
				}
			}
			let merge_clause=MergeClause{pattern_part:pattern_part,match_items:match_items,create_items:create_items};
			let clause=Clause::MergeClause(merge_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::MERGE);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_MergeAction}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_MergeAction(&mut self, ctx: &OC_MergeActionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Create}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Create(&mut self, ctx: &OC_CreateContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::CREATE);
			let pattern_return=self.visit(&*ctx.oC_Pattern().unwrap());
			let mut pattern:Vec<PatternPart>=Vec::<PatternPart>::default();
			if let VisitorReturnType::Pattern(p)=pattern_return{
				pattern=p.clone();
			}
			let create_clause=CreateClause{pattern:pattern};
			let clause=Clause::CreateClause(create_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::CREATE);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Set}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Set(&mut self, ctx: &OC_SetContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::SET);
			let mut vec_set_item=Vec::<SetItem>::default();
			for item in ctx.oC_SetItem_all(){
				let set_item=self.visit(&*item);
				if let VisitorReturnType::SetItem(s)=set_item{
					vec_set_item.push(s);
				}
			}
			let set_clause=SetClause{vec_set_item:vec_set_item};
			let clause=Clause::SetClause(set_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::SET);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_SetItem}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_SetItem(&mut self, ctx: &OC_SetItemContext<'input>) -> Self::Return {
			let mut variable=String::default();
			let mut property_expr=ExprType::default();
			let mut sign=String::default();
			let mut expr=ExprType::default();
			let mut node_labels=Vec::<String>::default();
			if(ctx.oC_PropertyExpression().is_some()){
				let property_expr_return=self.visit(&*ctx.oC_PropertyExpression().unwrap());
				if let VisitorReturnType::Expr(e)=property_expr_return{
					property_expr=e;
				}
				sign="=".to_string();
				let expr_return=self.visit(&*ctx.oC_Expression().unwrap());
				if let VisitorReturnType::Expr(e)=expr_return{
					expr=e;
				}
			}
			else{
				variable=ctx.oC_Variable().unwrap().get_text();
				if(!self.is_variable_defined(variable.clone())){
					panic!("{} is not defined",variable.clone());
				}
				for c in ctx.get_children(){
					if(c.get_text()=="+="||c.get_text()=="="){
						sign=c.get_text();
						break;
					}
				}
				if(ctx.oC_Expression().is_some()){
					let expr_return=self.visit(&*ctx.oC_Expression().unwrap());
					if let VisitorReturnType::Expr(e)=expr_return{
					expr=e;
					}
				}
				else{
					let node_labels_return=self.visit(&*ctx.oC_NodeLabels().unwrap());
					if let VisitorReturnType::Labels(l)=node_labels_return{
						node_labels=l;
					}
				}
			}
			let set_item=SetItem{variable:variable,property_expression:property_expr,sign:sign,expression:expr,node_labels:node_labels};
			return VisitorReturnType::SetItem(set_item);
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Delete}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Delete(&mut self, ctx: &OC_DeleteContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::DELETE);
			let mut vec_expr=Vec::<ExprType>::default();
			for expr in ctx.oC_Expression_all(){
				let expr_return=self.visit(&*expr);
				let mut variable=String::default();
				if let VisitorReturnType::Expr(e)=expr_return{
					if let ExprType::Variable { variable_name }=e.clone(){
						variable=variable_name;
					}
					else{
						panic!("SymbolNodeType mismatch: expected Node, Path or Relationship");
					}
					vec_expr.push(e.clone());
					let symbols=self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.symbols.clone();
					//CYPHER_THROW_ASSERT(it != symbols.end());
					let symbol_node=symbols.get(&variable).unwrap();
					let _type=symbol_node._type.clone();
					if(_type!=SymbolNodeType::Node&&_type!=SymbolNodeType::Relationship&&_type!=SymbolNodeType::NamedPath){
						panic!("SymbolNodeType mismatch: expected Node, Path or Relationship");
					}
				}
			}
			let delete_clause=DeleteClause{vec_expr:vec_expr};
			let clause=Clause::DeleteClause(delete_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::DELETE);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Remove}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Remove(&mut self, ctx: &OC_RemoveContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::REMOVE);
			let mut remove_items=Vec::<ExprType>::default();
			for item in ctx.oC_RemoveItem_all(){
				let remove_item_return=self.visit(&*item);
				if let VisitorReturnType::Expr(e)=remove_item_return{
					remove_items.push(e);
				}
			}
			let remove_clause=RemoveClause{remove_items:remove_items};
			let clause=Clause::RemoveClause(remove_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::REMOVE);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RemoveItem}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RemoveItem(&mut self, ctx: &OC_RemoveItemContext<'input>) -> Self::Return {
			if(ctx.oC_PropertyExpression().is_some()){
				let mut atom=ExprType::default();
				let mut property=String::default();
				let property_expr=ctx.oC_PropertyExpression().unwrap();
				let atom_return=self.visit(&*property_expr.oC_Atom().unwrap());
				if let VisitorReturnType::Expr(e)=atom_return{
					atom=e.clone();
					if let ExprType::Variable { variable_name }=e{}
					else{todo!("Remove item todo")};
				}
				if(property_expr.oC_PropertyLookup_all().is_empty()){todo!("Remove item todo");}

				let property_return=self.visit(&*property_expr.oC_PropertyLookup(0).unwrap());
				if let VisitorReturnType::StringLiteral { str }=property_return{
					property=str;
				}
				let expr=ExprType::Property { property_name: property, variable: Box::new(atom) };
				return VisitorReturnType::Expr(expr);
			}
			else{
				todo!("Remove item todo");
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_InQueryCall}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_InQueryCall(&mut self, ctx: &OC_InQueryCallContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::INQUERYCALL);
			let mut yield_items=Vec::<String>::default();
			let mut procedure_name=String::default();
			let mut parameters=Vec::<ExprType>::default();
			let invocation_return=self.visit(&*ctx.oC_ExplicitProcedureInvocation().unwrap());
			if let VisitorReturnType::ProcedureInvocation(p)=invocation_return{
				procedure_name=p.procedure_name;
				parameters=p.parameters;
			}
			if(ctx.oC_YieldItems().is_some()){
				let yield_items_return=self.visit(&*ctx.oC_YieldItems().unwrap());
				if let VisitorReturnType::YieldItems(y)=yield_items_return{
					yield_items=y;
				}
			}
			let inquery_call_clause=InqueryCallClause{procedure_name:procedure_name,parameters:parameters,yield_items:yield_items};
			//todo:将yield_item add symbol


			//todo:将yield_item add symbol
			let clause=Clause::InqueryCallClause(inquery_call_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::INQUERYCALL);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_StandaloneCall}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_StandaloneCall(&mut self, ctx: &OC_StandaloneCallContext<'input>) -> Self::Return {
			//先初始化相应的single query和query part
			let temp:SingleQuery=Default::default();
			self.regular_query.single_querys.push(temp);
			let temp:QueryPart=Default::default();
			self.regular_query.single_querys[self.current_query].query_parts.push(temp);


			let mut yield_items=Vec::<String>::default();
			let mut procedure_name=String::default();
			let mut parameters=Vec::<ExprType>::default();
			let mut invocation_return=VisitorReturnType::default();
			if ctx.oC_ImplicitProcedureInvocation().is_some(){
				invocation_return=self.visit(&*ctx.oC_ImplicitProcedureInvocation().unwrap());
			}
			else{
				invocation_return=self.visit(&*ctx.oC_ExplicitProcedureInvocation().unwrap());
			}
			if let VisitorReturnType::ProcedureInvocation(p)=invocation_return{
				procedure_name=p.procedure_name;
				parameters=p.parameters;
			}
			if(ctx.oC_YieldItems().is_some()){
				let yield_items_return=self.visit(&*ctx.oC_YieldItems().unwrap());
				if let VisitorReturnType::YieldItems(y)=yield_items_return{
					yield_items=y;
				}
			}
			let standalone_call_clause=StandaloneCallClause{procedure_name:procedure_name.to_ascii_lowercase(),parameters:parameters,yield_items:yield_items};
			//todo:将yield_item add symbol
			let clause=Clause::StandaloneCallClause(standalone_call_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			//self.visit_children(ctx)
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_YieldItems}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_YieldItems(&mut self, ctx: &OC_YieldItemsContext<'input>) -> Self::Return {
			let mut yield_items=Vec::<String>::default();
			for item in ctx.oC_YieldItem_all(){
				if(item.AS().is_some()){todo!("Yield items todo");}
				let yield_item=item.oC_Variable().unwrap().get_text();
				//添加到符号表
				self.add_symbol(yield_item.clone(), SymbolNodeType::Constant, SymbolNodeScope::Local);
				yield_items.push(item.oC_Variable().unwrap().get_text());
			}
			VisitorReturnType::YieldItems(yield_items)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_YieldItem}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_YieldItem(&mut self, ctx: &OC_YieldItemContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_With}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_With(&mut self, ctx: &OC_WithContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::WITH);
			let projection_body_return=self.visit(&*ctx.oC_ProjectionBody().unwrap());
			let mut projection_body=ProjectionBody::default();
			let mut where_expr=ExprType::default();
			if let VisitorReturnType::ProjectionBody(p)=projection_body_return{
				projection_body=p;
			}
			if(ctx.oC_Where().is_some()){
				let where_expr_return=self.visit(&*ctx.oC_Where().unwrap());
				if let  VisitorReturnType::Expr(e)=where_expr_return{
					where_expr=e;
				}
			}
			let with_clause=WithClause{projection_body:projection_body,where_expr:where_expr};
			let clause=Clause::WithClause(with_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.curr_part_id+=1;
			self.current_part+=1;
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.symbol_table_id=self.curr_part_id;
			self.symbol_idx=self.with_carry.len();
			
			for i in 0..self.with_carry.len(){
				self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.symbols.insert(self.with_carry[i].0.clone(), SymbolNode { id: i, _type: self.with_carry[i].1.clone(), scope: SymbolNodeScope::Argument });
			}
			self.with_carry.clear();
			self.leaveclause(ClauseType::WITH);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Return}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Return(&mut self, ctx: &OC_ReturnContext<'input>) -> Self::Return {
			//创建对应的ReturnClause数据结构
			self.enterclause(ClauseType::RETURN);
			let projection_body_return=self.visit(&*ctx.oC_ProjectionBody().unwrap());
			let mut projection_body=ProjectionBody::default();
			if let VisitorReturnType::ProjectionBody(p)=projection_body_return{
				projection_body=p;
			}
			let return_clause=ReturnClause{projection_body:projection_body};
			let clause=Clause::ReturnClause(return_clause);
			self.regular_query.single_querys[self.current_query].query_parts[self.current_part].add_clause(clause);
			self.leaveclause(ClauseType::RETURN);
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ProjectionBody}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ProjectionBody(&mut self, ctx: &OC_ProjectionBodyContext<'input>) -> Self::Return {
			let mut projection_body:ProjectionBody=Default::default();
			//判断是否含DISTINCT
			if ctx.DISTINCT().is_some(){
				projection_body.distinct=true;
			}
			if ctx.oC_Skip().is_some(){
				let vrt_expr_skip=self.visit(&*ctx.oC_Skip().unwrap());
				if let VisitorReturnType::Expr(expr)=vrt_expr_skip{
					projection_body.skip=expr;
				}
			}
			if ctx.oC_Limit().is_some(){
				let vrt_expr_limit=self.visit(&*ctx.oC_Limit().unwrap());
				if let VisitorReturnType::Expr(expr)=vrt_expr_limit{
					projection_body.limit=expr;
				}
			}
			let return_items=self.visit(&*ctx.oC_ProjectionItems().unwrap()).to_return_items().clone();
			projection_body.return_items=return_items.clone();

			if ctx.oC_Order().is_some(){
				let vrt_sort_items=self.visit(&*ctx.oC_Order().unwrap());
				if let VisitorReturnType::SortItems(sort_items)=vrt_sort_items{
					for sort_item in &sort_items{
						let mut find=false;
						for index in 0..return_items.len(){
							//println!("expr:{:?},{:?}",sort_item.expr,return_items[index].expr);
							//if sort_item.expr.get_type()==ExprTypeName::Variable||sort_item.expr.get_type()==ExprTypeName::Property{
								if sort_item.expr==return_items[index].expr||sort_item.expr.to_String()==return_items[index].as_variable{
									projection_body.sort.push(SortItemIndex { index: index, is_asc: sort_item.is_asc });
									find=true;
									break;
								}
							//}
							//else{panic!("invalid argument for order by")}
						}
						if !find{panic!("variable {} not defined",sort_item.expr.to_String())}
					}
				}
			}

			VisitorReturnType::ProjectionBody(projection_body)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ProjectionItems}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ProjectionItems(&mut self, ctx: &OC_ProjectionItemsContext<'input>) -> Self::Return {
			//访问所有的oC_ProjectionItem，将返回结果加入到Vec中并返回Vec
			let mut items:Vec<ReturnItem>=Default::default();
			for oC_ProjectionItem in  ctx.oC_ProjectionItem_all(){
				let vrt_return_item=self.visit(&*oC_ProjectionItem);
				if let VisitorReturnType::ReturnItem { return_item } =vrt_return_item{
					items.push(*return_item);
				}
			}
			VisitorReturnType::ReturnItems(items)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ProjectionItem}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ProjectionItem(&mut self, ctx: &OC_ProjectionItemContext<'input>) -> Self::Return {
			//返回ReturnItem
			let vrt_expr=self.visit(&*ctx.oC_Expression().unwrap());
			let mut as_variable:String=Default::default();
			if ctx.oC_Variable().is_some(){
				as_variable=ctx.oC_Variable().unwrap().get_text();
			}
			if(self.inclause(ClauseType::WITH)){
				let mut variable=String::default();
				if let VisitorReturnType::Expr(e)=vrt_expr.clone(){
					if let ExprType::Variable { variable_name }=e{
						variable=variable_name;
					}
				}
				if(as_variable.is_empty()&&variable.is_empty()){
					panic!("Non-variable expression in WITH must be aliased")
				}
				let mut type_=SymbolNodeType::default();
				let symbols=self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table.symbols.clone();
				if(symbols.contains_key(&variable))
				{
					type_=symbols.get(&variable).unwrap()._type.clone();
				}
				else{
					type_=SymbolNodeType::Constant;
				}
				if(as_variable.is_empty()){
					self.add_symbol(variable, type_, SymbolNodeScope::Local);
				}
				else{
					self.add_symbol(as_variable.clone(), type_, SymbolNodeScope::Local);
				}
			}
			if let VisitorReturnType::Expr(expr)=vrt_expr{
				let item=ReturnItem{
					expr,
					as_variable,
				};
				return VisitorReturnType::ReturnItem{return_item:Box::new(item)};
			}
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Order}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Order(&mut self, ctx: &OC_OrderContext<'input>) -> Self::Return {
			//访问所有的oC_SortItem，并将返回的SortItem加入到Vec中，并返回Vec
			self.enterclause(ClauseType::ORDERBY);
			let mut sort_items:Vec<SortItem>=Default::default();
			for oC_SortItem in ctx.oC_SortItem_all(){
				let vrt_sort_item=self.visit(&*oC_SortItem);
				if let VisitorReturnType::SortItem(sort_item)=vrt_sort_item{
					sort_items.push(sort_item);
				}
			}
			self.leaveclause(ClauseType::ORDERBY);
			VisitorReturnType::SortItems(sort_items)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Skip}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Skip(&mut self, ctx: &OC_SkipContext<'input>) -> Self::Return {
			//访问oC_Expression，并返回对应的Expr
			self.visit(&*ctx.oC_Expression().unwrap())
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Limit}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Limit(&mut self, ctx: &OC_LimitContext<'input>) -> Self::Return {
			//访问oC_Expression，并返回对应的Expr
			self.visit(&*ctx.oC_Expression().unwrap())
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_SortItem}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_SortItem(&mut self, ctx: &OC_SortItemContext<'input>) -> Self::Return {
			//访问oC_Expression并判断是否为升序，并返回对应的SortItem
			let vrt_expr=self.visit(&*ctx.oC_Expression().unwrap());
			let mut is_asc:bool=true;
			if ctx.DESC().is_some(){
				is_asc=false;
			}
			if let VisitorReturnType::Expr(expr) =vrt_expr{
				let sort_item=SortItem{
					expr,
					is_asc,
				};
				return VisitorReturnType::SortItem(sort_item);
			}
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Where}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Where(&mut self, ctx: &OC_WhereContext<'input>) -> Self::Return {
			self.enterclause(ClauseType::WHERE);
			let mut expr=ExprType::default();
			let expr_return=self.visit(&*ctx.oC_Expression().unwrap());
			if let VisitorReturnType::Expr(e)=expr_return{
				expr=e;
			}
			if let ExprType::Label { labels, variable }=expr.clone(){
				expr.label_to_filter();
			}
			if let ExprType::Filter(f)=expr.clone(){}
			else {panic!("where expression type wrong");}
			self.leaveclause(ClauseType::WHERE);
			return VisitorReturnType::Expr(expr);
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Pattern}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Pattern(&mut self, ctx: &OC_PatternContext<'input>) -> Self::Return {
			let mut pattern:Vec<PatternPart>=Default::default();
			//访问所有的oC_PatternPart，将结果(PatternElement)加入到Vec中
			for oC_PatternPart in ctx.oC_PatternPart_all() {
				let vrt_pe=self.visit(&*oC_PatternPart);
				if let VisitorReturnType::PatternPart(pe)=vrt_pe{
					pattern.push(pe);
				}
			}
			VisitorReturnType::Pattern(pattern)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PatternPart}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PatternPart(&mut self, ctx: &OC_PatternPartContext<'input>) -> Self::Return {
			//修改patternElement中的路径变量名
			if ctx.oC_Variable().is_some(){
				let vrt_pe=self.visit(&*ctx.oC_AnonymousPatternPart().unwrap());
				if let VisitorReturnType::PatternPart(mut pe)=vrt_pe{
					pe.path_variable=ctx.oC_Variable().unwrap().get_text();
					self.add_symbol(pe.path_variable.clone(), SymbolNodeType::NamedPath, SymbolNodeScope::Local);
					return VisitorReturnType::PatternPart(pe);
				};
			}
			return self.visit_children(ctx);
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_AnonymousPatternPart}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_AnonymousPatternPart(&mut self, ctx: &OC_AnonymousPatternPartContext<'input>) -> Self::Return {
			//直接访问oC_PatternElement，获得PatternElement实例
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PatternElement}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PatternElement(&mut self, ctx: &OC_PatternElementContext<'input>) -> Self::Return {
			// (oC_PatternElement) 的情况直接访问oC_PatternElement节点并返回
			if ctx.oC_PatternElement().is_some(){
				return self.visit(&*ctx.oC_PatternElement().unwrap());
			}
			//获取NodePattern
			let mut node_pattern:NodePattern=Default::default();
			let vrt_np=self.visit(&*ctx.oC_NodePattern().unwrap());
			if let VisitorReturnType::NodePattern(np)=vrt_np{
				node_pattern=np;
			}
			//访问所有的oC_PatternElementChain，并将结果加到Vec中
			let mut pattern_element_chains:Vec<PatternElementChain>=Default::default();
			for oC_PatternElementChain in ctx.oC_PatternElementChain_all() {
				let vrt_pec=self.visit(&*oC_PatternElementChain);
				if let VisitorReturnType::PatternElementChain(pec)=vrt_pec{
					pattern_element_chains.push(pec);
				}
			}
			//返回patternElememt
			let pattern_part=PatternPart{
				node_pattern,
				pattern_element_chains,
				path_variable:Default::default(),
			};
			VisitorReturnType::PatternPart(pattern_part)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RelationshipsPattern}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RelationshipsPattern(&mut self, ctx: &OC_RelationshipsPatternContext<'input>) -> Self::Return {
			let mut node_pattern=NodePattern::default();
			let mut pattern_element_chains=Vec::<PatternElementChain>::default();
			let node_pattern_return=self.visit(&*ctx.oC_NodePattern().unwrap());
			if let VisitorReturnType::NodePattern(n)=node_pattern_return{
				node_pattern=n;
			}
			for pec in ctx.oC_PatternElementChain_all(){
				let pec_return=self.visit(&*pec);
				if let VisitorReturnType::PatternElementChain(p)=pec_return{
					pattern_element_chains.push(p);
				}
			}

			let pattern_part=PatternPart{
				node_pattern,
				pattern_element_chains,
				path_variable:Default::default(),
			};
			return VisitorReturnType::PatternPart(pattern_part);
			
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_NodePattern}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_NodePattern(&mut self, ctx: &OC_NodePatternContext<'input>) -> Self::Return {
			//若含oC_Variable，则访问Variable，得到对应的字符串。否则生成匿名变量
			let mut variable:String=Default::default();
			if ctx.oC_Variable().is_some(){
				let vrt_str=self.visit(&*ctx.oC_Variable().unwrap());
				if let VisitorReturnType::StringLiteral { str }=vrt_str{
					variable=str;
				}
			}else{
				variable=self.gen_anonymous(true);
			}
			//添加到符号表
			self.add_symbol(variable.clone(), SymbolNodeType::Node, SymbolNodeScope::Local);
			//获取labels
			let mut labels:Vec<String>=Default::default();
			if ctx.oC_NodeLabels().is_some(){
				let vrt_labels=self.visit(&*ctx.oC_NodeLabels().unwrap());
				if let VisitorReturnType::Labels(temp)=vrt_labels{
					labels=temp;
				}
			}
			//获取properties
			let mut properties:HashMap<String,ExprType>=Default::default();
			if ctx.oC_Properties().is_some(){
				let vrt_map=self.visit(&*ctx.oC_Properties().unwrap());
				if let VisitorReturnType::Expr(expr)=vrt_map{
					if let ExprType::MapLiteral(map)=expr{
						properties=*map;
					}
				}
			}
			//返回nodepattern
			let node_pattern=NodePattern{
				variable,
				labels,
				properties,
			};
			//设置当前访问的node_pattern
			self.curr_node_pattern=node_pattern.clone();
			VisitorReturnType::NodePattern(node_pattern)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PatternElementChain}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PatternElementChain(&mut self, ctx: &OC_PatternElementChainContext<'input>) -> Self::Return {
			//返回PatternElementChain
			//获取schema，当是可变长关系时，用于获取有效跳数。
			// println!("data_path:{}",self.lmdb_data_path.clone()+"/schema_data");
			let mut schema_env=EnvBuilder::new().open(String::from(self.lmdb_data_path.clone()+"/schema_data"), 0o777).unwrap();
			let db_handle:DbHandle = schema_env.get_default_db(DbFlags::empty()).unwrap();
			let mut txn:Transaction = schema_env.new_transaction().unwrap();
			let mut db:Database=txn.bind(&db_handle);
			let mut graph:SchemaGraph=Default::default();
			for schema in db.iter().unwrap(){
				graph=bincode::deserialize(schema.get_value()).unwrap();
				break;
			}
			// println!("schema:{:?}",graph);
			//println!("curr_node_pattern.labels:{:?}",self.curr_node_pattern.labels);
			let src_node_type=get_node_type_by_label( &self.curr_node_pattern.labels,&graph);

			let vrt_rp=self.visit(&*ctx.oC_RelationshipPattern().unwrap());
			let vrt_np=self.visit(&*ctx.oC_NodePattern().unwrap());
			if let VisitorReturnType::RelationshipPattern(mut rp)=vrt_rp{
				if let VisitorReturnType::NodePattern(np)=vrt_np{
					//设置有效跳数
					let (min_hop,max_hop)=rp.rd.range_literal.clone();
					if(min_hop<=max_hop && min_hop>-1){
						let dst_node_type=get_node_type_by_label( &np.labels,&graph);
						//println!("src type:{:?},dst type:{:?}",src_node_type,dst_node_type);
						//println!("direction:{:?}",rp.direction);
						let mut vlr=VarLenHelper::new(min_hop as usize,max_hop as usize,&graph,&src_node_type,&dst_node_type,&rp.direction);
						vlr.get_effective_hops();
						rp.rd.effective_hops=vlr.effective_hops.clone();
						// println!("有效跳数:{:?}",rp.rd.effective_hops);
					}
					let pec=PatternElementChain{
						rp,
						node_pattern:np,
					};
					return VisitorReturnType::PatternElementChain(pec);
				}
			}
			//wrong
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RelationshipPattern}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RelationshipPattern(&mut self, ctx: &OC_RelationshipPatternContext<'input>) -> Self::Return {
			//获取边的方向
			let mut direction:LinkDirection=Default::default();
			if ctx.oC_LeftArrowHead().is_some() && ctx.oC_RightArrowHead().is_none(){
				direction=LinkDirection::RightToLeft;
			}else if ctx.oC_RightArrowHead().is_some() && ctx.oC_LeftArrowHead().is_none(){
				direction=LinkDirection::LeftToRight;
			}else{
				direction=LinkDirection::NotSpecified;
			}
			//若含oC_RelationshipDetail规则，则访问oC_RelationshipDetail并返回对应的结果。否则，为()--()类型，只修改
			//边的变量名为匿名变量
			let mut rd:RelationshipDetail=Default::default();
			if ctx.oC_RelationshipDetail().is_some(){
				let vrt_rd=self.visit(&*ctx.oC_RelationshipDetail().unwrap());
				if let VisitorReturnType::RelationshipDetail(temp)=vrt_rd{
					rd=temp;
				}
			}else{
				rd.variable=self.gen_anonymous(false);
				//添加到符号表
				self.add_symbol(rd.variable.clone(), SymbolNodeType::Relationship, SymbolNodeScope::Local);
			}
			let rp=RelationshipPattern{
				direction, rd
			};
			VisitorReturnType::RelationshipPattern(rp)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RelationshipDetail}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RelationshipDetail(&mut self, ctx: &OC_RelationshipDetailContext<'input>) -> Self::Return {
			//若含oC_Variable规则，则直接访问并返回结果。否则，匿名生成边的变量名。
			let mut variable:String=Default::default();
			if ctx.oC_Variable().is_some(){
				let vrt_str=self.visit(&*ctx.oC_Variable().unwrap());
				if let VisitorReturnType::StringLiteral { str }=vrt_str{
					variable=str;
				}
			}else{
				variable=self.gen_anonymous(false);
			}
			//添加到符号表
			self.add_symbol(variable.clone(), SymbolNodeType::Relationship, SymbolNodeScope::Local);

			//获取边的lable集
			let mut labels:Vec<String>=Default::default();
			if ctx.oC_RelationshipTypes().is_some(){
				let vrt_labels=self.visit(&*ctx.oC_RelationshipTypes().unwrap());
				labels=vrt_labels.to_labels().clone();
			}
			//获取边的属性集
			let mut properties:HashMap<String,ExprType>=Default::default();
			if ctx.oC_Properties().is_some(){
				let vrt_expr =self.visit(&*ctx.oC_Properties().unwrap());
				if let VisitorReturnType::Expr(expr)=vrt_expr{
					if let ExprType::MapLiteral(map)=expr{
						properties=*map;
					}
				}
			}
			//边的范围，默认为(-1,-1)
			let mut range_literal=(-1,-1);
			if ctx.oC_RangeLiteral().is_some(){
				let vrt_range_literal=self.visit(&*ctx.oC_RangeLiteral().unwrap());
				if let VisitorReturnType::RangeLiteral(rl)=vrt_range_literal{
					range_literal=rl;
				}
			}
			
			let rd=RelationshipDetail { variable, 
				labels, 
				properties,
				range_literal,
    			effective_hops: Default::default(),
			};
			VisitorReturnType::RelationshipDetail(rd)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Properties}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Properties(&mut self, ctx: &OC_PropertiesContext<'input>) -> Self::Return {
			if ctx.oC_MapLiteral().is_some(){
				//访问oC_MapLiteral，并返回对应的结果
				self.visit_children(ctx)
			}else{
				//parameter暂时不支持
				VisitorReturnType::Never()
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RelationshipTypes}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RelationshipTypes(&mut self, ctx: &OC_RelationshipTypesContext<'input>) -> Self::Return {
			//访问所有的oC_RelTypeName，并将结果加入vec中，即边的label集
			let mut labels:Vec<String>=Default::default();
			for oC_RelTypeName in ctx.oC_RelTypeName_all() {
				let vrt_str=self.visit(&*oC_RelTypeName);
				if let VisitorReturnType::StringLiteral { str }=vrt_str{
					labels.push(str);
				}
			}
			VisitorReturnType::Labels(labels)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_NodeLabels}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_NodeLabels(&mut self, ctx: &OC_NodeLabelsContext<'input>) -> Self::Return {
			//访问所有的oC_NodeLabel，将返回的字符串加入Vec中，并返回Vec
			let mut labels:Vec<String>=Default::default();
			for oC_NodeLabel in  ctx.oC_NodeLabel_all(){
				let vrt_str=self.visit(&*oC_NodeLabel);
				if let VisitorReturnType::StringLiteral { str } =vrt_str{
					labels.push(str);
				}
			}
			VisitorReturnType::Labels(labels)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_NodeLabel}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_NodeLabel(&mut self, ctx: &OC_NodeLabelContext<'input>) -> Self::Return {
			//访问oC_LabelName，并返回标签对应的字符串
			let vrt_str=self.visit(&*ctx.oC_LabelName().unwrap());
			if let VisitorReturnType::StringLiteral {str}=vrt_str{
				return VisitorReturnType::StringLiteral {str};
			}
			return VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RangeLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RangeLiteral(&mut self, ctx: &OC_RangeLiteralContext<'input>) -> Self::Return {
			//case:
			// *    	[1..MAX]
			// *..		[1..MAX]
			// *..5		[1..5]
			// *2		[2..MAX]
			// *2.. 	[2..MAX]
			// *2..5	[2..5]

			//默认为(1,MAX)
			//访问所有的孩子，".."之前的数字修改0号位，".."之后的数字修改1号位
			let mut range_literal:(i64,i64)=(1,MAX_HOP);
			let mut contain_dot:bool=false;
			for child in ctx.get_children() {
				let str=child.get_text();
				if str==".."{
					contain_dot=true;
					continue;
				}
				let back_int=str.parse::<i64>();
				if back_int.is_ok(){
					if contain_dot{
						range_literal.1=back_int.unwrap();
					}else{
						range_literal.0=back_int.unwrap();
					}
				}
			}
			//println!("range:{:?}",range_literal);
			VisitorReturnType::RangeLiteral(range_literal)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_LabelName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_LabelName(&mut self, ctx: &OC_LabelNameContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RelTypeName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RelTypeName(&mut self, ctx: &OC_RelTypeNameContext<'input>) -> Self::Return {
			//直接访问oC_SchemaName得到关系的String
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PropertyExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PropertyExpression(&mut self, ctx: &OC_PropertyExpressionContext<'input>) -> Self::Return {
			let mut atom=ExprType::default();
			let mut key_name=String::default();
			let atom_return=self.visit(&*ctx.oC_Atom().unwrap());
			if let VisitorReturnType::Expr(e)=atom_return{
				atom=e;
			}
			let key_name_return=self.visit(&*ctx.oC_PropertyLookup(0).unwrap());
			if let VisitorReturnType::StringLiteral { str }=key_name_return{
				key_name=str;
			}
			let expr=ExprType::Property { property_name: key_name, variable: Box::new(atom) };
			VisitorReturnType::Expr(expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Expression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Expression(&mut self, ctx: &OC_ExpressionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_OrExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_OrExpression(&mut self, ctx: &OC_OrExpressionContext<'input>) -> Self::Return {
			if(ctx.OR_all().is_empty()){return self.visit_children(ctx);}
			let mut expr0=ExprType::default();
			let mut filter=Filter::default();
			let expr0_return=self.visit(&*ctx.oC_XorExpression(0).unwrap());
			if let VisitorReturnType::Expr(e)=expr0_return{
				expr0=e;
				if let ExprType::Label { labels, variable }=expr0.clone(){
					expr0.label_to_filter();
				}
				if let ExprType::Filter(f)=expr0{filter=f;}
				else {todo!("not implemented yet");}
			}
			for i in 1..ctx.oC_XorExpression_all().len(){
				let mut expr=ExprType::default();
				let e_return=self.visit(&*ctx.oC_XorExpression(i).unwrap());
				if let VisitorReturnType::Expr(e)=e_return{
					expr=e;
					if let ExprType::Label { labels, variable }=expr.clone(){
						expr.label_to_filter();
					}
					if let ExprType::Filter(f)=expr{filter=Filter::Binary(Box::new(filter), Box::new(f), LogicalOp::LBR_OR);}
					else {todo!("not implemented yet");}
				}	
			}
			let return_expr=ExprType::Filter(filter);
			VisitorReturnType::Expr(return_expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_XorExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_XorExpression(&mut self, ctx: &OC_XorExpressionContext<'input>) -> Self::Return {
			if(ctx.XOR_all().is_empty()){return self.visit_children(ctx);}
			let mut expr0=ExprType::default();
			let mut filter=Filter::default();
			let expr0_return=self.visit(&*ctx.oC_AndExpression(0).unwrap());
			if let VisitorReturnType::Expr(e)=expr0_return{
				expr0=e;
				if let ExprType::Label { labels, variable }=expr0.clone(){
					expr0.label_to_filter();
				}
				if let ExprType::Filter(f)=expr0{filter=f;}
				else {todo!("not implemented yet");}
			}
			for i in 1..ctx.oC_AndExpression_all().len(){
				let mut expr=ExprType::default();
				let e_return=self.visit(&*ctx.oC_AndExpression(i).unwrap());
				if let VisitorReturnType::Expr(e)=e_return{
					expr=e;
					if let ExprType::Label { labels, variable }=expr.clone(){
						expr.label_to_filter();
					}
					if let ExprType::Filter(f)=expr{filter=Filter::Binary(Box::new(filter), Box::new(f), LogicalOp::LBR_XOR);}
					else {todo!("not implemented yet");}
				}	
			}
			let return_expr=ExprType::Filter(filter);
			VisitorReturnType::Expr(return_expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_AndExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_AndExpression(&mut self, ctx: &OC_AndExpressionContext<'input>) -> Self::Return {
			if(ctx.AND_all().is_empty()){return self.visit_children(ctx);}
			let mut expr0=ExprType::default();
			let mut filter=Filter::default();
			let expr0_return=self.visit(&*ctx.oC_NotExpression(0).unwrap());
			if let VisitorReturnType::Expr(e)=expr0_return{
				expr0=e;
				if let ExprType::Label { labels, variable }=expr0.clone(){
					expr0.label_to_filter();
				}
				if let ExprType::Filter(f)=expr0{filter=f;}
				else {todo!("not implemented yet");}
			}
			for i in 1..ctx.oC_NotExpression_all().len(){
				let mut expr=ExprType::default();
				let e_return=self.visit(&*ctx.oC_NotExpression(i).unwrap());
				if let VisitorReturnType::Expr(e)=e_return{
					expr=e;
					if let ExprType::Label { labels, variable }=expr.clone(){
						expr.label_to_filter();
					}
					if let ExprType::Filter(f)=expr{filter=Filter::Binary(Box::new(filter), Box::new(f), LogicalOp::LBR_AND);}
					else {todo!("not implemented yet");}
				}	
			}
			let return_expr=ExprType::Filter(filter);
			VisitorReturnType::Expr(return_expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_NotExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_NotExpression(&mut self, ctx: &OC_NotExpressionContext<'input>) -> Self::Return {
			//偶数个not即不变
			if (ctx.NOT_all().len()/2)%2==0{
				return self.visit_children(ctx);
			}
			else{
				let mut filter=Filter::default();
				let expr_return=self.visit(&*ctx.oC_ComparisonExpression().unwrap());
				if let VisitorReturnType::Expr(e)=expr_return{
					if let ExprType::Filter(f)=e{filter=Filter::Unary(Box::new(f), LogicalOp::LBR_NOT);}
					else{panic!("Expression type error");}
				}
				let expr=ExprType::Filter(filter);
				VisitorReturnType::Expr(expr)
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ComparisonExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ComparisonExpression(&mut self, ctx: &OC_ComparisonExpressionContext<'input>) -> Self::Return {
			if ctx.oC_PartialComparisonExpression_all().len()>1{todo!("Several PartialComparisonExpressions not implemented yet");}
			else if ctx.oC_PartialComparisonExpression_all().len()==1{
				let mut expr_left=ExprType::default();
				let filter=Filter::default();
				let expr_left_return=self.visit(&*ctx.oC_StringListNullPredicateExpression().unwrap());
				if let VisitorReturnType::Expr(e)=expr_left_return{
					expr_left=e;
				}
				// match expr_left.clone(){
				// 	ExprType::Variable { variable_name } => {},
				// 	ExprType::Property { property_name, variable } => {},
				// 	ExprType::Function(_) => {},
				// 	_ => panic!("error around '{}'",ctx.get_text()),
    			// }
				let mut partial_comp_expr=PartialComparisonExpression::default();
				let partial_comp_expr_return=self.visit(&*ctx.oC_PartialComparisonExpression(0).unwrap());
				if let VisitorReturnType::PartialComparisonExpression(p)=partial_comp_expr_return{
					partial_comp_expr=p;
				}
				let arith_left=ArithExprNode::new(&expr_left, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
				let arith_right=ArithExprNode::new(&partial_comp_expr.expr, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
				let filter=Filter::RangeFilter(RangeFilter { compare_op: partial_comp_expr.compare_op, arith_expr_left: arith_left, arith_expr_right: arith_right });
				let return_expr=ExprType::Filter(filter);
				VisitorReturnType::Expr(return_expr)
			}
			else{
				return self.visit_children(ctx);
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PartialComparisonExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PartialComparisonExpression(&mut self, ctx: &OC_PartialComparisonExpressionContext<'input>) -> Self::Return {
			let mut expr=ExprType::default();
			let mut compare_op=CompareOp::default();
			let expr_return=self.visit(&*ctx.oC_StringListNullPredicateExpression().unwrap());
			if let VisitorReturnType::Expr(e)=expr_return{
				expr=e;
			}
			let compare_op_string=ctx.get_child(0).unwrap().get_text();
			match &compare_op_string[..]{
				"="=>{compare_op=CompareOp::LBR_EQ},
				"<>"=>{compare_op=CompareOp::LBR_NEQ},
				"<"=>{compare_op=CompareOp::LBR_LT},
				">"=>{compare_op=CompareOp::LBR_GT},
				"<="=>{compare_op=CompareOp::LBR_LE},
				">="=>{compare_op=CompareOp::LBR_GE},
				_=>panic!("impossible")
			}
			let partial_comp_expr=PartialComparisonExpression{expr:expr,compare_op:compare_op};
			VisitorReturnType::PartialComparisonExpression(partial_comp_expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_StringListNullPredicateExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_StringListNullPredicateExpression(&mut self, ctx: &OC_StringListNullPredicateExpressionContext<'input>) -> Self::Return {
			let length=ctx.oC_ListPredicateExpression_all().len()+ctx.oC_NullPredicateExpression_all().len()+ctx.oC_StringPredicateExpression_all().len();
			if length>1{
				todo!("several StringListNull expressions not implemented yet");
			}
			else if length==1{
				if(ctx.oC_StringPredicateExpression_all().len()==1){
					let mut expr_left=ExprType::default();
					let mut string_compare_op=StringCompareOp::default();
					let mut expr_right=ExprType::default();
					let expr_left_return=self.visit(&*ctx.oC_AddOrSubtractExpression().unwrap());
					if let VisitorReturnType::Expr(e)=expr_left_return{
						expr_left=e;
					}
					let string_pre_expr=self.visit(&*ctx.oC_StringPredicateExpression(0).unwrap());
					if let VisitorReturnType::StringPredicateExpression(s)=string_pre_expr{
						string_compare_op=s.compare_op;
						expr_right=s.expr;
					}
					let arith_expr_left=ArithExprNode::new(&expr_left, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
					let arith_expr_right=ArithExprNode::new(&expr_right, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
					let filter=Filter::StringFilter(StringFilter{arith_expr_left:arith_expr_left,arith_expr_right:arith_expr_right,compare_op:string_compare_op});
					let expr_return=ExprType::Filter(filter);
					VisitorReturnType::Expr(expr_return)
				}
				else if(ctx.oC_ListPredicateExpression_all().len()==1){
					let mut expr_left=ExprType::default();
					let mut expr_right=ExprType::default();
					let expr_left_return=self.visit(&*ctx.oC_AddOrSubtractExpression().unwrap());
					if let VisitorReturnType::Expr(e)=expr_left_return{
						expr_left=e;
					}
					let expr_right_return=self.visit(&*ctx.oC_ListPredicateExpression(0).unwrap().oC_AddOrSubtractExpression().unwrap());
					if let VisitorReturnType::Expr(e)=expr_right_return{
						expr_right=e;
					}
					let arith_expr_left=ArithExprNode::new(&expr_left, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
					let arith_expr_right=ArithExprNode::new(&expr_right, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
					let filter=Filter::InFilter(InFilter{arith_expr_left:arith_expr_left,arith_expr_right:arith_expr_right,producer_op:Default::default()});
					let expr_return=ExprType::Filter(filter);
					VisitorReturnType::Expr(expr_return)
				}
				else{
					let mut expr=ExprType::default();
					let mut is_null_op=bool::default();
					let expr_return=self.visit(&*ctx.oC_AddOrSubtractExpression().unwrap());
					if let VisitorReturnType::Expr(e)=expr_return{
						expr=e;
					}
					let is_null_return=self.visit(&*ctx.oC_NullPredicateExpression(0).unwrap());
					if let VisitorReturnType::StringLiteral { str }=is_null_return{
						if str=="is not null".to_string(){
							is_null_op=false;
						}
						else{
							is_null_op=true;
						}
					}
					let arith_expr=ArithExprNode::new(&expr, &self.regular_query.single_querys[self.current_query].query_parts[self.current_part].symbol_table);
					let filter=Filter::IsNullFilter(IsNullFilter{arith_expr:arith_expr,is_null_op:is_null_op});
					let expr_return=ExprType::Filter(filter);
					VisitorReturnType::Expr(expr_return)
				}
			}
			else{
				return self.visit_children(ctx);
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_StringPredicateExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_StringPredicateExpression(&mut self, ctx: &OC_StringPredicateExpressionContext<'input>) -> Self::Return {
			let mut string_compare_op=StringCompareOp::default();
			let mut expr=self.visit(&*ctx.oC_AddOrSubtractExpression().unwrap()).to_expr().clone();
			if ctx.STARTS().is_some(){
				string_compare_op=StringCompareOp::STARTS_WITH;
			}
			else if ctx.ENDS().is_some(){
				string_compare_op=StringCompareOp::ENDS_WITH;
			}
			else{
				string_compare_op=StringCompareOp::CONTAINS;
			}
			VisitorReturnType::StringPredicateExpression(StringPredicateExpression{expr:expr,compare_op:string_compare_op})
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ListPredicateExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ListPredicateExpression(&mut self, ctx: &OC_ListPredicateExpressionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_NullPredicateExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_NullPredicateExpression(&mut self, ctx: &OC_NullPredicateExpressionContext<'input>) -> Self::Return {
			if ctx.NOT().is_some(){
				return VisitorReturnType::StringLiteral { str: "is not null".to_string() };
			}
			else{
				return VisitorReturnType::StringLiteral { str: "is null".to_string() };
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_AddOrSubtractExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_AddOrSubtractExpression(&mut self, ctx: &OC_AddOrSubtractExpressionContext<'input>) -> Self::Return {
			if ctx.oC_MultiplyDivideModuloExpression_all().len()==1{
				return self.visit(&*ctx.oC_MultiplyDivideModuloExpression(0).unwrap());
			}
			let mut ops=Vec::<ExprType>::default();
			for child in ctx.get_children(){
				if child.get_text()=="+"||child.get_text()=="-"{
					ops.push(ExprType::StringLiteral(child.get_text().to_string()));
				}
			}
			let mut index=0;
			let mut expr_list=Vec::<ExprType>::default();
			for e in ctx.oC_MultiplyDivideModuloExpression_all(){
				let expr=self.visit(&*e).to_expr().clone();
				if let ExprType::Math(m)=expr{
					for math_expr in &**m{
						expr_list.push(math_expr.clone());
					}
				}
				else{expr_list.push(expr);}
				if index>0{expr_list.push(ops[index-1].clone());}
				index+=1;
			}
			let expr_return=ExprType::Math(Box::new(expr_list));
			VisitorReturnType::Expr(expr_return)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_MultiplyDivideModuloExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_MultiplyDivideModuloExpression(&mut self, ctx: &OC_MultiplyDivideModuloExpressionContext<'input>) -> Self::Return {
			if ctx.oC_PowerOfExpression_all().len()==1{
				return self.visit(&*ctx.oC_PowerOfExpression(0).unwrap());
			}
			let mut ops=Vec::<ExprType>::default();
			for child in ctx.get_children(){
				if child.get_text()=="*"||child.get_text()=="/"||child.get_text()=="%"{
					ops.push(ExprType::StringLiteral(child.get_text().to_string()));
				}
			}
			let mut index=0;
			let mut expr_list=Vec::<ExprType>::default();
			for e in ctx.oC_PowerOfExpression_all(){
				let expr=self.visit(&*e).to_expr().clone();
				if let ExprType::Math(m)=expr{
					for math_expr in &**m{
						expr_list.push(math_expr.clone());
					}
				}
				else{expr_list.push(expr);}
				if index>0{expr_list.push(ops[index-1].clone());}
				index+=1;
			}
			let expr_return=ExprType::Math(Box::new(expr_list));
			VisitorReturnType::Expr(expr_return)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PowerOfExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PowerOfExpression(&mut self, ctx: &OC_PowerOfExpressionContext<'input>) -> Self::Return {
			if ctx.oC_UnaryAddOrSubtractExpression_all().len()==1{
				return self.visit(&*ctx.oC_UnaryAddOrSubtractExpression(0).unwrap());
			}
			let mut expr_list=Vec::<ExprType>::default();
			let mut index=0;
			for e in ctx.oC_UnaryAddOrSubtractExpression_all(){
				let expr=self.visit(&*e).to_expr().clone();
				if let ExprType::Math(m)=expr{
					for math_expr in &**m{
						expr_list.push(math_expr.clone());
					}
				}
				else{expr_list.push(expr);}
				if index>0{expr_list.push(ExprType::StringLiteral("^".to_string()));}
				index+=1;
			}
			let expr_return=ExprType::Math(Box::new(expr_list));
			VisitorReturnType::Expr(expr_return)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_UnaryAddOrSubtractExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_UnaryAddOrSubtractExpression(&mut self, ctx: &OC_UnaryAddOrSubtractExpressionContext<'input>) -> Self::Return {
			let mut sign=false;
			for child in ctx.get_children(){
				if child.get_text()=="-"{
					sign=true;
				}
			}
			let mut expr=self.visit(&*ctx.oC_ListOperatorExpression().unwrap()).to_expr().clone();
			if sign{
				match expr{
					ExprType::IntegerLiteral(i) => {
						let value=-expr.to_Int();
						expr=ExprType::IntegerLiteral(value);
						return VisitorReturnType::Expr(expr);
					},
					ExprType::DoubleLiteral(d) => {
						let value=-expr.to_Double();
						expr=ExprType::DoubleLiteral(eq_float::F64(value));
						return VisitorReturnType::Expr(expr);
					},
					_=>{
						let mut expr_list=Vec::<ExprType>::default();
						let zero=ExprType::IntegerLiteral(0);
						let minus=ExprType::StringLiteral("-".to_string());
						expr_list.push(zero);
						expr_list.push(expr.clone());
						expr_list.push(minus);
						return VisitorReturnType::Expr(ExprType::Math(Box::new(expr_list)));
					}
    			}
			}
			VisitorReturnType::Expr(expr.clone())
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ListOperatorExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ListOperatorExpression(&mut self, ctx: &OC_ListOperatorExpressionContext<'input>) -> Self::Return {
			//with ['Anne', 'John', 'Bill', 'Diane', 'Eve'] AS names RETURN names[1] 会返回John
			//with ['Anne', 'John', 'Bill', 'Diane', 'Eve'] AS names RETURN names[1..3] 会返回[John,Bill]
			//之后用subscript函数处理
			if ctx.oC_Expression_all().len()>2{todo!("not implemented yet");}
			else if ctx.oC_Expression_all().len()==2{
				let mut flag=false;//判断是否为[expr .. expr]的情况,不是则todo
				for child in ctx.get_children(){
					if child.get_text()=="..".to_string(){flag=true;}
				}
				if !flag{todo!("not implemented yet");}
				else{
					let mut expr_list=Vec::<ExprType>::default();
					let expr=self.visit(&*ctx.oC_PropertyOrLabelsExpression().unwrap()).to_expr().clone();
					let func_name=ExprType::StringLiteral("subscript".to_string());
					let subscript_start=self.visit(&*ctx.oC_Expression(0).unwrap()).to_expr().clone();
					let subscript_end=self.visit(&*ctx.oC_Expression(1).unwrap()).to_expr().clone();
					expr_list.push(func_name);
					expr_list.push(ExprType::BoolLiteral(false));
					expr_list.push(expr);
					expr_list.push(subscript_start);
					expr_list.push(subscript_end);
					let expr_return=ExprType::Function(Box::new(expr_list));
					VisitorReturnType::Expr(expr_return)
				}
			}
			else if ctx.oC_Expression_all().len()==1{
				let mut expr_list=Vec::<ExprType>::default();
				let expr=self.visit(&*ctx.oC_PropertyOrLabelsExpression().unwrap()).to_expr().clone();
				let func_name=ExprType::StringLiteral("subscript".to_string());
				let subscript=self.visit(&*ctx.oC_Expression(0).unwrap()).to_expr().clone();
				expr_list.push(func_name);
				expr_list.push(ExprType::BoolLiteral(false));
				expr_list.push(expr);
				expr_list.push(subscript);
				let expr_return=ExprType::Function(Box::new(expr_list));
				VisitorReturnType::Expr(expr_return)
			}
			else{
				return self.visit_children(ctx);
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PropertyOrLabelsExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PropertyOrLabelsExpression(&mut self, ctx: &OC_PropertyOrLabelsExpressionContext<'input>) -> Self::Return {
			if ctx.get_child_count() ==1 {
				//直接返回访问oC_Atom的结果
				return self.visit_children(ctx);
			}
			if ctx.oC_PropertyLookup(0).is_some(){
				//访问oC_Atom和oC_PropertyLookup，返回类型为ExprType::Property
				let vrt_expr_atom=self.visit(&*ctx.oC_Atom().unwrap());
				let vrt_str_key_name=self.visit(&*ctx.oC_PropertyLookup(0).unwrap());
				if let VisitorReturnType::StringLiteral { str } = vrt_str_key_name  {
					if let VisitorReturnType::Expr(expr) = vrt_expr_atom{
						let temp_expr=ExprType::Property { property_name: (str), variable: Box::new(expr) };
						return VisitorReturnType::Expr(temp_expr);
					}
				}
			}else if ctx.oC_NodeLabels().is_some() {
				//访问oC_Atom和oC_PropertyLookup，返回类型为ExprType::Label
				let vrt_expr_atom=self.visit(&*ctx.oC_Atom().unwrap());
				let vrt_labels=self.visit(&*ctx.oC_NodeLabels().unwrap());
				if let VisitorReturnType::Expr(expr) = vrt_expr_atom{
					if let VisitorReturnType::Labels(labels) = vrt_labels{
						let temp_expr=ExprType::Label { labels: Box::new(labels), variable: Box::new(expr) };
						return VisitorReturnType::Expr(temp_expr);
					}
				}
			}
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PropertyLookup}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PropertyLookup(&mut self, ctx: &OC_PropertyLookupContext<'input>) -> Self::Return {
			//访问oC_PropertyKeyName，得到实体属性的字符串并返回
			let vrt_str=self.visit(&*ctx.oC_PropertyKeyName().unwrap());
			if let VisitorReturnType::StringLiteral {str}=vrt_str{
				return VisitorReturnType::StringLiteral {str};
			}
			return VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Atom}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Atom(&mut self, ctx: &OC_AtomContext<'input>) -> Self::Return {
			if ctx.oC_Literal().is_some(){
				//访问oC_Literal，得到对应的Expr
				return self.visit(&*ctx.oC_Literal().unwrap());
			}
			else if ctx.oC_Parameter().is_some(){
				let parameter=ctx.oC_Parameter().unwrap().get_text();
				self.add_symbol(parameter.clone(), SymbolNodeType::Parameter, SymbolNodeScope::Local);
				let expr=ExprType::Parameter(parameter);
				return VisitorReturnType::Expr(expr);
			}
			else if ctx.oC_CaseExpression().is_some(){
				return self.visit(&*ctx.oC_CaseExpression().unwrap());
			}
			else if ctx.COUNT().is_some(){
				let function_name=ExprType::StringLiteral("count".to_string());
				let mut vec_expr=Vec::<ExprType>::default();
				vec_expr.push(function_name);
				let list=ExprType::Function(Box::new(vec_expr));
				return VisitorReturnType::Expr(list);
			}
			else if ctx.oC_ListComprehension().is_some(){
				return self.visit(&*ctx.oC_ListComprehension().unwrap());
			}
			else if ctx.oC_PatternPredicate().is_some(){
				return self.visit_children(ctx);
			}
			else if ctx.oC_ParenthesizedExpression().is_some(){
				return self.visit_children(ctx);
			}
			else if ctx.oC_FunctionInvocation().is_some(){
				return self.visit(&*ctx.oC_FunctionInvocation().unwrap());
			}
			else if ctx.oC_Variable().is_some(){
				//访问oC_Variable，得到对应的字符串，返回ExprType::Variable类型
				let variable_name=ctx.oC_Variable().unwrap().get_text();
				let expr=ExprType::Variable{variable_name};
				return VisitorReturnType::Expr(expr);
			}
			else{
				//oC_PatternComprehension,oC_Quantifier,oC_ExistentialSubquery
				todo!("not implemented yet");
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_CaseExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_CaseExpression(&mut self, ctx: &OC_CaseExpressionContext<'input>) -> Self::Return {
			//根据case后有无expression和有无Else分为四种情况
			//两者都无为0,case后有无Else为1,case后无有Else为2,两者都有为3
			let mut case_expression=ExprType::default();
			let mut alternatives=Vec::<ExprType>::default();
			let mut else_expression=ExprType::default();
			if(ctx.oC_Expression_all().len()==1){
				if(ctx.ELSE().is_none()){case_expression=self.visit(&*ctx.oC_Expression(0).unwrap()).to_expr().clone();}
				else {else_expression=self.visit(&*ctx.oC_Expression(0).unwrap()).to_expr().clone();}
			}
			else if(ctx.oC_Expression_all().len()==2){
				case_expression=self.visit(&*ctx.oC_Expression(0).unwrap()).to_expr().clone();
				else_expression=self.visit(&*ctx.oC_Expression(1).unwrap()).to_expr().clone();
			}
			for alternative in ctx.oC_CaseAlternative_all(){
				let expr=self.visit(&*alternative).to_expr().clone();
				alternatives.push(expr);
			}
			let case_expr=ExprType::CaseExpr { case_expression: Box::new(case_expression), alternatives: Box::new(alternatives), else_expression: Box::new(else_expression) };
			VisitorReturnType::Expr(case_expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_CaseAlternative}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_CaseAlternative(&mut self, ctx: &OC_CaseAlternativeContext<'input>) -> Self::Return {
			let expr1=self.visit(&*ctx.oC_Expression(0).unwrap()).to_expr().clone();
			let expr2=self.visit(&*ctx.oC_Expression(1).unwrap()).to_expr().clone();
			VisitorReturnType::CasePairExpr(expr1, expr2)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ListComprehension}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ListComprehension(&mut self, ctx: &OC_ListComprehensionContext<'input>) -> Self::Return {
			//类似[x IN range(0,10) where x<>3 | x]
			let variable=self.visit(&*ctx.oC_FilterExpression().unwrap().oC_IdInColl().unwrap().oC_Variable().unwrap()).to_string_literal().clone();
			let in_expr=self.visit(&*ctx.oC_FilterExpression().unwrap().oC_IdInColl().unwrap().oC_Expression().unwrap()).to_expr().clone();
			let mut where_expr=ExprType::default();
			if ctx.oC_FilterExpression().unwrap().oC_Where().is_some(){
				where_expr=self.visit(&*ctx.oC_FilterExpression().unwrap().oC_Where().unwrap()).to_expr().clone();
			}
			let mut expr=ExprType::default();
			if ctx.oC_Expression().is_some(){
				expr=self.visit(&*ctx.oC_Expression().unwrap()).to_expr().clone();
			}
			let mut list=Vec::<ExprType>::default();
			// list.push(variable);
			list.push(ExprType::StringLiteral( variable.to_string() ));
			list.push(in_expr);
			list.push(where_expr);
			list.push(expr);
			VisitorReturnType::Expr(ExprType::ListComprehension(Box::new(list)))
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PatternComprehension}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PatternComprehension(&mut self, ctx: &OC_PatternComprehensionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Quantifier}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Quantifier(&mut self, ctx: &OC_QuantifierContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_FilterExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_FilterExpression(&mut self, ctx: &OC_FilterExpressionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PatternPredicate}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PatternPredicate(&mut self, ctx: &OC_PatternPredicateContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ParenthesizedExpression}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ParenthesizedExpression(&mut self, ctx: &OC_ParenthesizedExpressionContext<'input>) -> Self::Return {
			let expr=self.visit(&*ctx.oC_Expression().unwrap()).to_expr().clone();
			match expr{
				ExprType::Filter(_) => {},
				ExprType::Math(_) => {},
				_=>todo!("not implemented yet")
			}
			VisitorReturnType::Expr(expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_IdInColl}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_IdInColl(&mut self, ctx: &OC_IdInCollContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_FunctionInvocation}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_FunctionInvocation(&mut self, ctx: &OC_FunctionInvocationContext<'input>) -> Self::Return {
			let mut expr_list=Vec::<ExprType>::default();
			let mut function_name=ExprType::default();
			let name_return=self.visit(&*ctx.oC_FunctionName().unwrap());
			if let VisitorReturnType::StringLiteral { str }=name_return{
				function_name=ExprType::StringLiteral(str);
				expr_list.push(function_name);
			}
			let distinct=ExprType::BoolLiteral(ctx.DISTINCT().is_some());
			expr_list.push(distinct);

			for expr in ctx.oC_Expression_all(){
				let expr_return=self.visit(&*expr);
				if let VisitorReturnType::Expr(e)=expr_return{
					expr_list.push(e);
				}
			}
			let ret_expr=ExprType::Function(Box::new(expr_list));
			return VisitorReturnType::Expr(ret_expr);
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_FunctionName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_FunctionName(&mut self, ctx: &OC_FunctionNameContext<'input>) -> Self::Return {
			let mut function_name="".to_string();
			let name_space_return=self.visit(&*ctx.oC_Namespace().unwrap());
			if let VisitorReturnType::StringLiteral { str }=name_space_return{
				function_name.push_str(&str);
			}
			function_name.push_str(&ctx.oC_SymbolicName().unwrap().get_text());
			return VisitorReturnType::StringLiteral { str: function_name };
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ExistentialSubquery}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ExistentialSubquery(&mut self, ctx: &OC_ExistentialSubqueryContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ExplicitProcedureInvocation}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ExplicitProcedureInvocation(&mut self, ctx: &OC_ExplicitProcedureInvocationContext<'input>) -> Self::Return {
			let mut procedure_name=String::default();
			let mut parameters=Vec::<ExprType>::default();
			let procedure_name_return=self.visit(&*ctx.oC_ProcedureName().unwrap());
			if let VisitorReturnType::StringLiteral { str }=procedure_name_return{
				procedure_name=str;
			}
			for expr in ctx.oC_Expression_all(){
				let expr_return=self.visit(&*expr);
				if let VisitorReturnType::Expr(e)=expr_return{
					parameters.push(e);
				}
			}
			VisitorReturnType::ProcedureInvocation(ProcedureInvocation { procedure_name: procedure_name, parameters: parameters })
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ImplicitProcedureInvocation}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ImplicitProcedureInvocation(&mut self, ctx: &OC_ImplicitProcedureInvocationContext<'input>) -> Self::Return {
			let mut procedure_name=String::default();
			let procedure_name_return=self.visit(&*ctx.oC_ProcedureName().unwrap());
			if let VisitorReturnType::StringLiteral { str }=procedure_name_return{
				procedure_name=str;
			}
			let parameters=Vec::<ExprType>::default();
			VisitorReturnType::ProcedureInvocation(ProcedureInvocation { procedure_name: procedure_name, parameters: parameters })
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ProcedureResultField}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ProcedureResultField(&mut self, ctx: &OC_ProcedureResultFieldContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ProcedureName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ProcedureName(&mut self, ctx: &OC_ProcedureNameContext<'input>) -> Self::Return {
			let mut procedure_name="".to_string();
			let name_space_return=self.visit(&*ctx.oC_Namespace().unwrap());
			if let VisitorReturnType::StringLiteral { str }=name_space_return{
				procedure_name.push_str(&str);
			}
			procedure_name.push_str(&ctx.oC_SymbolicName().unwrap().get_text());
			return VisitorReturnType::StringLiteral { str: procedure_name };
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Namespace}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Namespace(&mut self, ctx: &OC_NamespaceContext<'input>) -> Self::Return {
			let mut name_space="".to_string();
			for s in ctx.oC_SymbolicName_all(){
				name_space.push_str(&s.get_text());
				name_space.push('.');
			}
			return VisitorReturnType::StringLiteral { str: name_space };
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Variable}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Variable(&mut self, ctx: &OC_VariableContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Literal}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Literal(&mut self, ctx: &OC_LiteralContext<'input>) -> Self::Return {
			if ctx.oC_NumberLiteral().is_some() {
				//访问DoubleLiteral或IntegerLiteral，返回对应的Expr
				return self.visit_children(ctx);
			}else if ctx.StringLiteral().is_some(){
				//将匹配终结符的内容转为ExprType::StringLiteral类型，并返回Expr
				let str=ctx.StringLiteral().unwrap().get_text();
				let str=str[1..str.len()-1].to_string();
				let expr=ExprType::StringLiteral(str);
				return VisitorReturnType::Expr(expr);
			}else if ctx.oC_BooleanLiteral().is_some() {
				//访问BooleanLiteral，得到对应的Expr
				return self.visit_children(ctx);
			}else if ctx.NULL().is_some(){	
				//返回空字面量的Expr
				return VisitorReturnType::Expr(ExprType::NullLiteral());
			}else{
				//TODO:MapLiteral, ListLiteral
				self.visit_children(ctx)
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_BooleanLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_BooleanLiteral(&mut self, ctx: &OC_BooleanLiteralContext<'input>) -> Self::Return {
			//将文本转为bool，类型为ExprType::BoolLiteral。并返回Expr
			if ctx.TRUE().is_some(){
				return VisitorReturnType::Expr(ExprType::BoolLiteral(true));
			}else{
				return VisitorReturnType::Expr(ExprType::BoolLiteral(false));
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_NumberLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_NumberLiteral(&mut self, ctx: &OC_NumberLiteralContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_IntegerLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_IntegerLiteral(&mut self, ctx: &OC_IntegerLiteralContext<'input>) -> Self::Return {
			//将文本转为int，类型为ExprType::IntegerLiteral。并返回Expr
			let int_str=ctx.get_text();
			let int=int_str.parse::<i64>().unwrap();
			let expr=ExprType::IntegerLiteral(int);
			VisitorReturnType::Expr(expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_DoubleLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_DoubleLiteral(&mut self, ctx: &OC_DoubleLiteralContext<'input>) -> Self::Return {
			//将文本转为double，类型为ExprType::DoubleLiteral。并返回Expr
			let double_str=ctx.get_text();
			let double=double_str.parse::<f64>().unwrap();
			let expr=ExprType::DoubleLiteral(eq_float::F64(double));
			VisitorReturnType::Expr(expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ListLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ListLiteral(&mut self, ctx: &OC_ListLiteralContext<'input>) -> Self::Return {
			let mut list_literal=Vec::<ExprType>::default();
			for expr in ctx.oC_Expression_all(){
				let expr_return=self.visit(&*expr);
				if let VisitorReturnType::Expr(e)=expr_return{
					list_literal.push(e);
				}
			}
			let list_expr=ExprType::List(Box::new(list_literal));
			return VisitorReturnType::Expr(list_expr);
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_MapLiteral}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_MapLiteral(&mut self, ctx: &OC_MapLiteralContext<'input>) -> Self::Return {
			let mut map:HashMap<String,ExprType>=Default::default();

			let mut index=0;
			let len=ctx.oC_PropertyKeyName_all().len();
			while index <len{
				let vrt_str_name=self.visit(&*ctx.oC_PropertyKeyName(index).unwrap());
				let vrt_expr=self.visit(&*ctx.oC_Expression(index).unwrap());
				if let VisitorReturnType::StringLiteral { str }=vrt_str_name{
					if let VisitorReturnType::Expr(expr)=vrt_expr{
						map.insert(str, expr);
					}
				}
				index+=1;
			}

			let expr=ExprType::MapLiteral(Box::new(map));
			VisitorReturnType::Expr(expr)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_PropertyKeyName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_PropertyKeyName(&mut self, ctx: &OC_PropertyKeyNameContext<'input>) -> Self::Return {
			//访问schemaName，得到String
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Parameter}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Parameter(&mut self, ctx: &OC_ParameterContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_SchemaName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_SchemaName(&mut self, ctx: &OC_SchemaNameContext<'input>) -> Self::Return {
			if ctx.oC_ReservedWord().is_some(){
				//直接返回关键字对应的字符串
				VisitorReturnType::StringLiteral { str: ctx.get_text() }
			}else{
				//匹配oC_SymbolicName的情况,直接返回访问oC_SymbolicName的结果，得到符号对应的字符串
				self.visit(&*ctx.oC_SymbolicName().unwrap())
			}
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_ReservedWord}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_ReservedWord(&mut self, ctx: &OC_ReservedWordContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_SymbolicName}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_SymbolicName(&mut self, ctx: &OC_SymbolicNameContext<'input>) -> Self::Return {
			//直接返回非终结符对应的字符串
			let name =ctx.get_text();
			VisitorReturnType::StringLiteral{ str: name }
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_LeftArrowHead}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_LeftArrowHead(&mut self, ctx: &OC_LeftArrowHeadContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_RightArrowHead}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_RightArrowHead(&mut self, ctx: &OC_RightArrowHeadContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link CypherParser#oC_Dash}.
	 * @param ctx the parse tree
	 */
		fn visit_oC_Dash(&mut self, ctx: &OC_DashContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}
}

pub fn get_node_type_by_label(labels:&Vec<String>,schema_graph:&SchemaGraph)->Option<String>{
	if labels.is_empty(){
		return None;
	}
	let labels=labels.clone().into_iter().collect::<HashSet<String>>();
	// println!("labels:{:?}",labels);
	let mut curr_type=&String::default();
	let mut curr_len=0;
	for node in  &schema_graph.nodes{
		for base_node in &node.1.base_nodes {
			let base_node_labels=&base_node.labels;
			let len=base_node_labels.len();
			if base_node_labels.is_superset(&labels) && len>curr_len{
				curr_len=len;
				curr_type=node.0;
			}
		}
	}
	return Some(curr_type.clone());
}