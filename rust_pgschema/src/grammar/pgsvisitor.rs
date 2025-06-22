#![allow(nonstandard_style)]
// Generated from grammar/pgs.g4 by ANTLR 4.8
use antlr_rust::tree::{ParseTreeVisitor,ParseTreeVisitorCompat};
use super::pgsparser::*;

/**
 * This interface defines a complete generic visitor for a parse tree produced
 * by {@link pgsParser}.
 */
pub trait pgsVisitor<'input>: ParseTreeVisitor<'input,pgsParserContextType>{
	/**
	 * Visit a parse tree produced by {@link pgsParser#pgs}.
	 * @param ctx the parse tree
	 */
	fn visit_pgs(&mut self, ctx: &PgsContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#createType}.
	 * @param ctx the parse tree
	 */
	fn visit_createType(&mut self, ctx: &CreateTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#createNodeType}.
	 * @param ctx the parse tree
	 */
	fn visit_createNodeType(&mut self, ctx: &CreateNodeTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#createEdgeType}.
	 * @param ctx the parse tree
	 */
	fn visit_createEdgeType(&mut self, ctx: &CreateEdgeTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#createGraphType}.
	 * @param ctx the parse tree
	 */
	fn visit_createGraphType(&mut self, ctx: &CreateGraphTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#graphType}.
	 * @param ctx the parse tree
	 */
	fn visit_graphType(&mut self, ctx: &GraphTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#typeForm}.
	 * @param ctx the parse tree
	 */
	fn visit_typeForm(&mut self, ctx: &TypeFormContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#graphTypeDefinition}.
	 * @param ctx the parse tree
	 */
	fn visit_graphTypeDefinition(&mut self, ctx: &GraphTypeDefinitionContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#elementTypes}.
	 * @param ctx the parse tree
	 */
	fn visit_elementTypes(&mut self, ctx: &ElementTypesContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#elementType}.
	 * @param ctx the parse tree
	 */
	fn visit_elementType(&mut self, ctx: &ElementTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#nodeType}.
	 * @param ctx the parse tree
	 */
	fn visit_nodeType(&mut self, ctx: &NodeTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#edgeType}.
	 * @param ctx the parse tree
	 */
	fn visit_edgeType(&mut self, ctx: &EdgeTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#middleType}.
	 * @param ctx the parse tree
	 */
	fn visit_middleType(&mut self, ctx: &MiddleTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#endpointType}.
	 * @param ctx the parse tree
	 */
	fn visit_endpointType(&mut self, ctx: &EndpointTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelPropertySpec}.
	 * @param ctx the parse tree
	 */
	fn visit_labelPropertySpec(&mut self, ctx: &LabelPropertySpecContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelSpec}.
	 * @param ctx the parse tree
	 */
	fn visit_labelSpec(&mut self, ctx: &LabelSpecContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#propertySpec}.
	 * @param ctx the parse tree
	 */
	fn visit_propertySpec(&mut self, ctx: &PropertySpecContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#properties}.
	 * @param ctx the parse tree
	 */
	fn visit_properties(&mut self, ctx: &PropertiesContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#property}.
	 * @param ctx the parse tree
	 */
	fn visit_property(&mut self, ctx: &PropertyContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#propertyType}.
	 * @param ctx the parse tree
	 */
	fn visit_propertyType(&mut self, ctx: &PropertyTypeContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#key}.
	 * @param ctx the parse tree
	 */
	fn visit_key(&mut self, ctx: &KeyContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelName}.
	 * @param ctx the parse tree
	 */
	fn visit_labelName(&mut self, ctx: &LabelNameContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#typeName}.
	 * @param ctx the parse tree
	 */
	fn visit_typeName(&mut self, ctx: &TypeNameContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#dash}.
	 * @param ctx the parse tree
	 */
	fn visit_dash(&mut self, ctx: &DashContext<'input>) { self.visit_children(ctx) }

	/**
	 * Visit a parse tree produced by {@link pgsParser#rightArrowHead}.
	 * @param ctx the parse tree
	 */
	fn visit_rightArrowHead(&mut self, ctx: &RightArrowHeadContext<'input>) { self.visit_children(ctx) }

}

pub trait pgsVisitorCompat<'input>:ParseTreeVisitorCompat<'input, Node= pgsParserContextType>{
	/**
	 * Visit a parse tree produced by {@link pgsParser#pgs}.
	 * @param ctx the parse tree
	 */
		fn visit_pgs(&mut self, ctx: &PgsContext<'input>) -> Self::Return {
			self.visit_children(ctx)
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
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#edgeType}.
	 * @param ctx the parse tree
	 */
		fn visit_edgeType(&mut self, ctx: &EdgeTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#middleType}.
	 * @param ctx the parse tree
	 */
		fn visit_middleType(&mut self, ctx: &MiddleTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#endpointType}.
	 * @param ctx the parse tree
	 */
		fn visit_endpointType(&mut self, ctx: &EndpointTypeContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelPropertySpec}.
	 * @param ctx the parse tree
	 */
		fn visit_labelPropertySpec(&mut self, ctx: &LabelPropertySpecContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#labelSpec}.
	 * @param ctx the parse tree
	 */
		fn visit_labelSpec(&mut self, ctx: &LabelSpecContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#propertySpec}.
	 * @param ctx the parse tree
	 */
		fn visit_propertySpec(&mut self, ctx: &PropertySpecContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#properties}.
	 * @param ctx the parse tree
	 */
		fn visit_properties(&mut self, ctx: &PropertiesContext<'input>) -> Self::Return {
			self.visit_children(ctx)
		}

	/**
	 * Visit a parse tree produced by {@link pgsParser#property}.
	 * @param ctx the parse tree
	 */
		fn visit_property(&mut self, ctx: &PropertyContext<'input>) -> Self::Return {
			self.visit_children(ctx)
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

impl<'input,T> pgsVisitor<'input> for T
where
	T: pgsVisitorCompat<'input>
{
	fn visit_pgs(&mut self, ctx: &PgsContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_pgs(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_createType(&mut self, ctx: &CreateTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_createType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_createNodeType(&mut self, ctx: &CreateNodeTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_createNodeType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_createEdgeType(&mut self, ctx: &CreateEdgeTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_createEdgeType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_createGraphType(&mut self, ctx: &CreateGraphTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_createGraphType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_graphType(&mut self, ctx: &GraphTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_graphType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_typeForm(&mut self, ctx: &TypeFormContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_typeForm(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_graphTypeDefinition(&mut self, ctx: &GraphTypeDefinitionContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_graphTypeDefinition(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_elementTypes(&mut self, ctx: &ElementTypesContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_elementTypes(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_elementType(&mut self, ctx: &ElementTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_elementType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_nodeType(&mut self, ctx: &NodeTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_nodeType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_edgeType(&mut self, ctx: &EdgeTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_edgeType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_middleType(&mut self, ctx: &MiddleTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_middleType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_endpointType(&mut self, ctx: &EndpointTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_endpointType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_labelPropertySpec(&mut self, ctx: &LabelPropertySpecContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_labelPropertySpec(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_labelSpec(&mut self, ctx: &LabelSpecContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_labelSpec(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_propertySpec(&mut self, ctx: &PropertySpecContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_propertySpec(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_properties(&mut self, ctx: &PropertiesContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_properties(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_property(&mut self, ctx: &PropertyContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_property(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_propertyType(&mut self, ctx: &PropertyTypeContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_propertyType(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_key(&mut self, ctx: &KeyContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_key(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_labelName(&mut self, ctx: &LabelNameContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_labelName(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_typeName(&mut self, ctx: &TypeNameContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_typeName(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_dash(&mut self, ctx: &DashContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_dash(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

	fn visit_rightArrowHead(&mut self, ctx: &RightArrowHeadContext<'input>){
		let result = <Self as pgsVisitorCompat>::visit_rightArrowHead(self, ctx);
        *<Self as ParseTreeVisitorCompat>::temp_result(self) = result;
	}

}