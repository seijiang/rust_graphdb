use antlr_rust::{tree::ParseTreeVisitorCompat};
use crate::{grammar::{pgsparser::*, pgsVisitorCompat},*};
use std::{collections::{HashMap, HashSet}};
use std::string::String;
use antlr_rust::tree::ParseTree;
use std::io::{self, BufRead};
// use ast::ToJsonString;
//自定义Visitor
#[derive(Default,Debug)]
pub struct MyVisitor{
    pub ret:VisitorReturnType,
	pub graph:Graph,
	pub current_type_name:String,
	pub current_graph_name:String,
	pub current_label_name:String,
	pub current_type:HashSet<String>,
}


//为MyVisitor实现ParseTreeVisitorCompat特性，其是pgsVisitorCompat特性的约束
impl<'input> ParseTreeVisitorCompat<'input> for MyVisitor{
    type Node =pgsParserContextType;
    type Return =VisitorReturnType;
    fn temp_result(&mut self) -> &mut Self::Return {
        &mut self.ret
    }

}

//实现打印解析后的模式
impl  MyVisitor{
	pub fn print_schema(&self){
		println!("================Graph================");
		println!("Graph type name：{}",&self.graph.type_name);
		println!("----------------Nodes----------------");
		// println!("nodes def：");
		let mut i=0;
		for node in &self.graph.nodes{
			println!("Node {}:",i);
			println!("  Node type name：{}",node.0);
			println!("  BaseNodes :");
			let mut j=0;
			for base_node in &node.1.base_nodes{
				println!("    BaseNode {}:",j);
				println!("      {:?}",base_node);
				j+=1;
			}
			i+=1;
		}
		println!("----------------Edges----------------");
		let mut i=0;
		for edge in &self.graph.edges{
			println!("Edge {}:",i);
			println!("  Edge type name：{}",edge.0);
			println!("  BaseEdges :");
			let mut j=0;
			let temp=edge.1;
			for base_edge in &edge.1.base_edges {
				println!("    BaseEdge {}:",j);
				//println!("	src node feasible type name:{:?}",base_edge_type.src_node.type_name);
				println!("	    src type name :{:?}",base_edge.src_type_name);
				println!("	    mid node :{:?}",base_edge.mid_node);
				//println!("	dst node feasible type name:{:?}\n",base_edge_type.dst_node.type_name);
				println!("	    dst type name :{:?}\n",base_edge.dst_type_name);
				j+=1;
			}
			i+=1;
		}
		println!("==================================");
	}
}

//重写带返回值的visit方法
impl<'input> pgsVisitorCompat<'input> for MyVisitor{
    /**
	 * Visit a parse tree produced by {@link pgsParser#pgs}.
	 * @param ctx the parse tree
	 */
		fn visit_pgs(&mut self, ctx: &PgsContext<'input>) -> Self::Return {
            self.visit_children(ctx);
			// self.print_schema();
            VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#createType}.
	 * @param ctx the parse tree
	 */
		fn visit_createType(&mut self, ctx: &CreateTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#createNodeType}.
	 * @param ctx the parse tree
	 */
		fn visit_createNodeType(&mut self, ctx: &CreateNodeTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#createEdgeType}.
	 * @param ctx the parse tree
	 */
		fn visit_createEdgeType(&mut self, ctx: &CreateEdgeTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#createGraphType}.
	 * @param ctx the parse tree
	 */
		fn visit_createGraphType(&mut self, ctx: &CreateGraphTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#graphType}.
	 * @param ctx the parse tree
	 */
		fn visit_graphType(&mut self, ctx: &GraphTypeContext<'input>) -> Self::Return {
			//新建一个图模式对象
			self.current_graph_name=ctx.typeName().unwrap().get_text();
			self.graph=Default::default();
			self.graph.type_name=self.current_graph_name.clone();
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#typeForm}.
	 * @param ctx the parse tree
	 */
		fn visit_typeForm(&mut self, ctx: &TypeFormContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#graphTypeDefinition}.
	 * @param ctx the parse tree
	 */
		fn visit_graphTypeDefinition(&mut self, ctx: &GraphTypeDefinitionContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#elementTypes}.
	 * @param ctx the parse tree
	 */
		fn visit_elementTypes(&mut self, ctx: &ElementTypesContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#elementType}.
	 * @param ctx the parse tree
	 */
		fn visit_elementType(&mut self, ctx: &ElementTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#nodeType}.
	 * @param ctx the parse tree
	 */
		fn visit_nodeType(&mut self, ctx: &NodeTypeContext<'input>) -> Self::Return {
            let type_name=ctx.typeName().unwrap().StringLiteral().unwrap().get_text();
			self.current_type_name=type_name;
            let vrt_bns=self.visit(&*ctx.labelPropertySpec().unwrap());
			if let VisitorReturnType::Node(bns)=vrt_bns{
				//新建一个点对象，并插入到图模式
				let node=Node{
					type_name:self.current_type_name.clone(),
					base_nodes:bns,
				};
				self.graph.nodes.insert(self.current_type_name.clone(), node);
			}
            VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#edgeType}.
	 * @param ctx the parse tree
	 */
		fn visit_edgeType(&mut self, ctx: &EdgeTypeContext<'input>) -> Self::Return {
			//将起点类型名加入到集合中
			let vrt_src_bns=self.visit(&*ctx.endpointType(0).unwrap());
			let src_types=self.current_type.clone();
			self.current_type.clear();

			let vrt_mid_bns=self.visit(&*ctx.middleType().unwrap());
			//将终点类型名加入到集合中
			let vrt_dst_bns=self.visit(&*ctx.endpointType(1).unwrap());
			let dst_types=self.current_type.clone();
			self.current_type.clear();

			let edge_type_name=ctx.middleType().unwrap().typeName().unwrap().get_text();
			let mut vec_base_edge:Vec<BaseEdge>=Vec::<BaseEdge>::default();
			//遍历端点类型名，中间点base node集合，新建base edge并加入到集合中
			if let VisitorReturnType::Node(mid_bns)=vrt_mid_bns {
				let mut base_edges:Vec<BaseEdge>=Default::default();
				for src_type in &src_types {
					for mid_bn in &mid_bns {
						for dst_type in &dst_types {
							let base_edge=BaseEdge{
								src_type_name:src_type.clone(),
								mid_node:mid_bn.clone(),
								dst_type_name:dst_type.clone(),
							};
							base_edges.push(base_edge);
						}
					}
				}
				//新建边模式，并加入到图模式中
				let edge=Edge{
					base_edges:base_edges,
					type_name:edge_type_name.clone(),
				};
				self.graph.edges.insert(edge_type_name, edge);
			}
			VisitorReturnType::Never()
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#middleType}.
	 * @param ctx the parse tree
	 */
		fn visit_middleType(&mut self, ctx: &MiddleTypeContext<'input>) -> Self::Return {
			self.visit(&*ctx.labelPropertySpec().unwrap())
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#endpointType}.
	 * @param ctx the parse tree
	 */
		fn visit_endpointType(&mut self, ctx: &EndpointTypeContext<'input>) -> Self::Return {
			self.visit(&*ctx.labelPropertySpec().unwrap())
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelPropertySpec}.
	 * @param ctx the parse tree
	 */
		fn visit_labelPropertySpec(&mut self, ctx: &LabelPropertySpecContext<'input>) -> Self::Return {            
            let mut vrt_base_node=self.visit(&*ctx.labelSpec().unwrap());
			//若propertySpec不存在，直接返回BaseNodeType集合
			if !ctx.propertySpec().is_some(){
				return vrt_base_node;
			}
			//若propertySpec存在，则返回加入当前type对应的属性后的BaseNodeType集合
			let mut base_node:Vec<BaseNode>=Default::default();
			if let VisitorReturnType::Node(bns)=&mut vrt_base_node{
				//将属性直接加入BaseNodeTypes的属性中
				if let VisitorReturnType::Properties(pros)=self.visit(&*ctx.propertySpec().unwrap()){
					for bn in bns{
						for pro in &pros{
							if !bn.properties.contains_key(pro.0){
								bn.properties.insert(pro.0.clone(), pro.1.clone());
							}
						}
						base_node.push(bn.clone());
					}
				}
			}
            VisitorReturnType::Node(base_node)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelSpec}.
	 * @param ctx the parse tree
	 */
		fn visit_labelSpec(&mut self, ctx: &LabelSpecContext<'input>) -> Self::Return {
			let mut base_nodes:Vec<BaseNode>=Default::default();
			if ctx.OR().is_some() {
				//或的情况，返回的BaseNodeType集为两个labelspec对应集合的并
				let vrt_bns_lhs=self.visit(&*ctx.labelSpec(0).unwrap());
				let vrt_bns_rhs=self.visit(&*ctx.labelSpec(1).unwrap());
				if let VisitorReturnType::Node(bns)=vrt_bns_lhs{
					for bn in bns  {
						base_nodes.push(bn);
					}
				}
				if let VisitorReturnType::Node(bns)=vrt_bns_rhs{
					for bn in bns  {
						base_nodes.push(bn);
					}
				}
			}else if ctx.AND().is_some(){
				//和的情况，返回的BaseNodeType集为两个labelspec对应集合的组合
				let vrt_bns_lhs=self.visit(&*ctx.labelSpec(0).unwrap());
				let vrt_bns_rhs=self.visit(&*ctx.labelSpec(1).unwrap());
				if let VisitorReturnType::Node(bns_lhs)=vrt_bns_lhs{
					if let VisitorReturnType::Node(bns_rhs)=vrt_bns_rhs{
						for bn_lhs in bns_lhs  {
							for bn_rhs in &bns_rhs {
								let mut temp_label:HashSet<String>=HashSet::clone(&bn_lhs.labels);
								for label in &bn_rhs.labels  {
									temp_label.insert(label.clone());
								}
								let mut temp_properties:HashMap<String,(bool,Type,bool)>=HashMap::clone(&bn_lhs.properties);
								for property in &bn_rhs.properties  {
									if !temp_properties.contains_key(property.0){
										temp_properties.insert(property.0.clone(), property.1.clone());
									}
								}
								base_nodes.push(BaseNode{
									labels:temp_label,
									properties:temp_properties,
								})
							}
						}
					}
				}
			}else if ctx.QUESTION().is_some(){
				//？的情况，返回的BaseNodeType集为对应的labelspec的集合加上一个空标签，空内容的formal集合
				let bns=self.visit(&*ctx.labelSpec(0).unwrap());
				if let VisitorReturnType::Node(bns)=bns{
					base_nodes=bns.clone();
					base_nodes.push(BaseNode{
						labels:Default::default(),
						properties:Default::default(),
					})
				}
			}else{
				if ctx.labelSpec(0).is_some(){
					//括号括起来的情况，直接返回visit(labelSpec)的结果
					return self.visit(&*ctx.labelSpec(0).unwrap());
				}else{
					//labelName的情况
					let label_name=ctx.labelName().unwrap().get_text();
					if label_name.contains("Type"){
						//继承于其它的type,返回为继承类型对应的BaseNodeType集
						let mut temp_bns=self.graph.nodes.get_mut(&label_name).unwrap().clone().base_nodes;
						base_nodes.clone_from(&temp_bns);
						//用于记录边模式下起始点的类型
						self.current_label_name=label_name.clone();

						self.current_type.insert(label_name.clone());
					}else{
						//单个label，返回的BaseNodeType集包含一个单标签和空内容对应的BaseNodeType
						let bn=BaseNode{
							labels:HashSet::from([label_name]),
							properties:Default::default(),
						};
						base_nodes.push(bn);
					}
				}
			}
			//返回本类型对应的BaseNodeTypes集合
			return VisitorReturnType::Node(base_nodes);
		}
	/**
	 * Visit a parse tree produced by {@link pgsParser#propertySpec}.
	 * @param ctx the parse tree
	 */
		fn visit_propertySpec(&mut self, ctx: &PropertySpecContext<'input>) -> Self::Return {
            if ctx.properties().is_some(){
				//若有properties非终结符，则访问并返回VisitorReturnType::Properties(Default::default())
                return self.visit(&*ctx.properties().unwrap());
            }
			//否则，直接返回空的Map
			return VisitorReturnType::Properties(Default::default());
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#properties}.
	 * @param ctx the parse tree
	 */
		fn visit_properties(&mut self, ctx: &PropertiesContext<'input>) -> Self::Return {
            let len=ctx.property_all().len();
            let mut properties:HashMap<String,(bool,Type,bool)>=HashMap::new();
            for property in ctx.property_all() {
                let vrt_property=self.visit(&*property);
                if let VisitorReturnType::Property{property_name, is_optional,property_type}=vrt_property{
					properties.insert(property_name, (is_optional,property_type,false));
				}
            }
			//返回HashMap，包含了属性值和属性类型的映射关系
            VisitorReturnType::Properties(properties)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#property}.
	 * @param ctx the parse tree
	 */
		fn visit_property(&mut self, ctx: &PropertyContext<'input>) -> Self::Return {
			let is_optional=ctx.OPTIONAL().is_some();
            let property_name=ctx.key().unwrap().get_text();
            let property_type_str=ctx.propertyType().unwrap().get_text();
			let property_type=match property_type_str.to_uppercase().as_str() {
				"STRING" =>{
					Type::TypeString
				},
				"DATE" =>{
					Type::TypeDate
				},
				"DATETIME"=>{
					Type::TypeDatetime
				}
				"INT"=>{
					Type::TypeInt
				},
				"FLOAT"=>{
					Type::TypeFloat
				},
				"BOOL"=>{
					Type::TypeBool
				}

				_=>{
					panic!("wrong type!!!");
				}
			};
			//返回属性名和其枚举类型
            VisitorReturnType::Property{property_name, is_optional,property_type}
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#propertyType}.
	 * @param ctx the parse tree
	 */
		fn visit_propertyType(&mut self, ctx: &PropertyTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#key}.
	 * @param ctx the parse tree
	 */
		fn visit_key(&mut self, ctx: &KeyContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelName}.
	 * @param ctx the parse tree
	 */
		fn visit_labelName(&mut self, ctx: &LabelNameContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#typeName}.
	 * @param ctx the parse tree
	 */
		fn visit_typeName(&mut self, ctx: &TypeNameContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#dash}.
	 * @param ctx the parse tree
	 */
		fn visit_dash(&mut self, ctx: &DashContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#rightArrowHead}.
	 * @param ctx the parse tree
	 */
		fn visit_rightArrowHead(&mut self, ctx: &RightArrowHeadContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

}
