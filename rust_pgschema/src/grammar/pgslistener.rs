#![allow(nonstandard_style)]
// Generated from grammar/pgs.g4 by ANTLR 4.8
use antlr_rust::tree::ParseTreeListener;
use super::pgsparser::*;

pub trait pgsListener<'input> : ParseTreeListener<'input,pgsParserContextType>{
/**
 * Enter a parse tree produced by {@link pgsParser#pgs}.
 * @param ctx the parse tree
 */
fn enter_pgs(&mut self, _ctx: &PgsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#pgs}.
 * @param ctx the parse tree
 */
fn exit_pgs(&mut self, _ctx: &PgsContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#createType}.
 * @param ctx the parse tree
 */
fn enter_createType(&mut self, _ctx: &CreateTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#createType}.
 * @param ctx the parse tree
 */
fn exit_createType(&mut self, _ctx: &CreateTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#createNodeType}.
 * @param ctx the parse tree
 */
fn enter_createNodeType(&mut self, _ctx: &CreateNodeTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#createNodeType}.
 * @param ctx the parse tree
 */
fn exit_createNodeType(&mut self, _ctx: &CreateNodeTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#createEdgeType}.
 * @param ctx the parse tree
 */
fn enter_createEdgeType(&mut self, _ctx: &CreateEdgeTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#createEdgeType}.
 * @param ctx the parse tree
 */
fn exit_createEdgeType(&mut self, _ctx: &CreateEdgeTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#createGraphType}.
 * @param ctx the parse tree
 */
fn enter_createGraphType(&mut self, _ctx: &CreateGraphTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#createGraphType}.
 * @param ctx the parse tree
 */
fn exit_createGraphType(&mut self, _ctx: &CreateGraphTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#graphType}.
 * @param ctx the parse tree
 */
fn enter_graphType(&mut self, _ctx: &GraphTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#graphType}.
 * @param ctx the parse tree
 */
fn exit_graphType(&mut self, _ctx: &GraphTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#typeForm}.
 * @param ctx the parse tree
 */
fn enter_typeForm(&mut self, _ctx: &TypeFormContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#typeForm}.
 * @param ctx the parse tree
 */
fn exit_typeForm(&mut self, _ctx: &TypeFormContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#graphTypeDefinition}.
 * @param ctx the parse tree
 */
fn enter_graphTypeDefinition(&mut self, _ctx: &GraphTypeDefinitionContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#graphTypeDefinition}.
 * @param ctx the parse tree
 */
fn exit_graphTypeDefinition(&mut self, _ctx: &GraphTypeDefinitionContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#elementTypes}.
 * @param ctx the parse tree
 */
fn enter_elementTypes(&mut self, _ctx: &ElementTypesContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#elementTypes}.
 * @param ctx the parse tree
 */
fn exit_elementTypes(&mut self, _ctx: &ElementTypesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#elementType}.
 * @param ctx the parse tree
 */
fn enter_elementType(&mut self, _ctx: &ElementTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#elementType}.
 * @param ctx the parse tree
 */
fn exit_elementType(&mut self, _ctx: &ElementTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#nodeType}.
 * @param ctx the parse tree
 */
fn enter_nodeType(&mut self, _ctx: &NodeTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#nodeType}.
 * @param ctx the parse tree
 */
fn exit_nodeType(&mut self, _ctx: &NodeTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#edgeType}.
 * @param ctx the parse tree
 */
fn enter_edgeType(&mut self, _ctx: &EdgeTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#edgeType}.
 * @param ctx the parse tree
 */
fn exit_edgeType(&mut self, _ctx: &EdgeTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#middleType}.
 * @param ctx the parse tree
 */
fn enter_middleType(&mut self, _ctx: &MiddleTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#middleType}.
 * @param ctx the parse tree
 */
fn exit_middleType(&mut self, _ctx: &MiddleTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#endpointType}.
 * @param ctx the parse tree
 */
fn enter_endpointType(&mut self, _ctx: &EndpointTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#endpointType}.
 * @param ctx the parse tree
 */
fn exit_endpointType(&mut self, _ctx: &EndpointTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#labelPropertySpec}.
 * @param ctx the parse tree
 */
fn enter_labelPropertySpec(&mut self, _ctx: &LabelPropertySpecContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#labelPropertySpec}.
 * @param ctx the parse tree
 */
fn exit_labelPropertySpec(&mut self, _ctx: &LabelPropertySpecContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#labelSpec}.
 * @param ctx the parse tree
 */
fn enter_labelSpec(&mut self, _ctx: &LabelSpecContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#labelSpec}.
 * @param ctx the parse tree
 */
fn exit_labelSpec(&mut self, _ctx: &LabelSpecContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#propertySpec}.
 * @param ctx the parse tree
 */
fn enter_propertySpec(&mut self, _ctx: &PropertySpecContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#propertySpec}.
 * @param ctx the parse tree
 */
fn exit_propertySpec(&mut self, _ctx: &PropertySpecContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#properties}.
 * @param ctx the parse tree
 */
fn enter_properties(&mut self, _ctx: &PropertiesContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#properties}.
 * @param ctx the parse tree
 */
fn exit_properties(&mut self, _ctx: &PropertiesContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#property}.
 * @param ctx the parse tree
 */
fn enter_property(&mut self, _ctx: &PropertyContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#property}.
 * @param ctx the parse tree
 */
fn exit_property(&mut self, _ctx: &PropertyContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#propertyType}.
 * @param ctx the parse tree
 */
fn enter_propertyType(&mut self, _ctx: &PropertyTypeContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#propertyType}.
 * @param ctx the parse tree
 */
fn exit_propertyType(&mut self, _ctx: &PropertyTypeContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#key}.
 * @param ctx the parse tree
 */
fn enter_key(&mut self, _ctx: &KeyContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#key}.
 * @param ctx the parse tree
 */
fn exit_key(&mut self, _ctx: &KeyContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#labelName}.
 * @param ctx the parse tree
 */
fn enter_labelName(&mut self, _ctx: &LabelNameContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#labelName}.
 * @param ctx the parse tree
 */
fn exit_labelName(&mut self, _ctx: &LabelNameContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#typeName}.
 * @param ctx the parse tree
 */
fn enter_typeName(&mut self, _ctx: &TypeNameContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#typeName}.
 * @param ctx the parse tree
 */
fn exit_typeName(&mut self, _ctx: &TypeNameContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#dash}.
 * @param ctx the parse tree
 */
fn enter_dash(&mut self, _ctx: &DashContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#dash}.
 * @param ctx the parse tree
 */
fn exit_dash(&mut self, _ctx: &DashContext<'input>) { }
/**
 * Enter a parse tree produced by {@link pgsParser#rightArrowHead}.
 * @param ctx the parse tree
 */
fn enter_rightArrowHead(&mut self, _ctx: &RightArrowHeadContext<'input>) { }
/**
 * Exit a parse tree produced by {@link pgsParser#rightArrowHead}.
 * @param ctx the parse tree
 */
fn exit_rightArrowHead(&mut self, _ctx: &RightArrowHeadContext<'input>) { }

}

antlr_rust::coerce_from!{ 'input : pgsListener<'input> }


