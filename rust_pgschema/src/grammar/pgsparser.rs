// Generated from grammar/pgs.g4 by ANTLR 4.8
#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(nonstandard_style)]
#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_braces)]
use antlr_rust::PredictionContextCache;
use antlr_rust::parser::{Parser, BaseParser, ParserRecog, ParserNodeType};
use antlr_rust::token_stream::TokenStream;
use antlr_rust::TokenSource;
use antlr_rust::parser_atn_simulator::ParserATNSimulator;
use antlr_rust::errors::*;
use antlr_rust::rule_context::{BaseRuleContext, CustomRuleContext, RuleContext};
use antlr_rust::recognizer::{Recognizer,Actions};
use antlr_rust::atn_deserializer::ATNDeserializer;
use antlr_rust::dfa::DFA;
use antlr_rust::atn::{ATN, INVALID_ALT};
use antlr_rust::error_strategy::{ErrorStrategy, DefaultErrorStrategy};
use antlr_rust::parser_rule_context::{BaseParserRuleContext, ParserRuleContext,cast,cast_mut};
use antlr_rust::tree::*;
use antlr_rust::token::{TOKEN_EOF,OwningToken,Token};
use antlr_rust::int_stream::EOF;
use antlr_rust::vocabulary::{Vocabulary,VocabularyImpl};
use antlr_rust::token_factory::{CommonTokenFactory,TokenFactory, TokenAware};
use super::pgslistener::*;
use super::pgsvisitor::*;

use antlr_rust::lazy_static;
use antlr_rust::{TidAble,TidExt};

use std::marker::PhantomData;
use std::sync::Arc;
use std::rc::Rc;
use std::convert::TryFrom;
use std::cell::RefCell;
use std::ops::{DerefMut, Deref};
use std::borrow::{Borrow,BorrowMut};
use std::any::{Any,TypeId};

		pub const T__0:isize=1; 
		pub const T__1:isize=2; 
		pub const T__2:isize=3; 
		pub const T__3:isize=4; 
		pub const T__4:isize=5; 
		pub const T__5:isize=6; 
		pub const T__6:isize=7; 
		pub const T__7:isize=8; 
		pub const T__8:isize=9; 
		pub const T__9:isize=10; 
		pub const T__10:isize=11; 
		pub const T__11:isize=12; 
		pub const T__12:isize=13; 
		pub const T__13:isize=14; 
		pub const T__14:isize=15; 
		pub const T__15:isize=16; 
		pub const T__16:isize=17; 
		pub const T__17:isize=18; 
		pub const T__18:isize=19; 
		pub const T__19:isize=20; 
		pub const T__20:isize=21; 
		pub const T__21:isize=22; 
		pub const T__22:isize=23; 
		pub const T__23:isize=24; 
		pub const T__24:isize=25; 
		pub const T__25:isize=26; 
		pub const CREATE:isize=27; 
		pub const NODE:isize=28; 
		pub const EDGE:isize=29; 
		pub const OPEN:isize=30; 
		pub const OPTIONAL:isize=31; 
		pub const TYPE:isize=32; 
		pub const GRAPH:isize=33; 
		pub const STRICT:isize=34; 
		pub const LOOSE:isize=35; 
		pub const ABSTRACT:isize=36; 
		pub const IMPORTS:isize=37; 
		pub const SP:isize=38; 
		pub const OR:isize=39; 
		pub const AND:isize=40; 
		pub const QUESTION:isize=41; 
		pub const WHITESPACE:isize=42; 
		pub const StringLiteral:isize=43; 
		pub const EscapedChar:isize=44; 
		pub const HexDigit:isize=45; 
		pub const Digit:isize=46; 
		pub const NonZeroDigit:isize=47; 
		pub const NonZeroOctDigit:isize=48; 
		pub const HexLetter:isize=49; 
		pub const ZeroDigit:isize=50;
	pub const RULE_pgs:usize = 0; 
	pub const RULE_createType:usize = 1; 
	pub const RULE_createNodeType:usize = 2; 
	pub const RULE_createEdgeType:usize = 3; 
	pub const RULE_createGraphType:usize = 4; 
	pub const RULE_graphType:usize = 5; 
	pub const RULE_typeForm:usize = 6; 
	pub const RULE_graphTypeDefinition:usize = 7; 
	pub const RULE_elementTypes:usize = 8; 
	pub const RULE_elementType:usize = 9; 
	pub const RULE_nodeType:usize = 10; 
	pub const RULE_edgeType:usize = 11; 
	pub const RULE_middleType:usize = 12; 
	pub const RULE_endpointType:usize = 13; 
	pub const RULE_labelPropertySpec:usize = 14; 
	pub const RULE_labelSpec:usize = 15; 
	pub const RULE_propertySpec:usize = 16; 
	pub const RULE_properties:usize = 17; 
	pub const RULE_property:usize = 18; 
	pub const RULE_propertyType:usize = 19; 
	pub const RULE_key:usize = 20; 
	pub const RULE_labelName:usize = 21; 
	pub const RULE_typeName:usize = 22; 
	pub const RULE_dash:usize = 23; 
	pub const RULE_rightArrowHead:usize = 24;
	pub const ruleNames: [&'static str; 25] =  [
		"pgs", "createType", "createNodeType", "createEdgeType", "createGraphType", 
		"graphType", "typeForm", "graphTypeDefinition", "elementTypes", "elementType", 
		"nodeType", "edgeType", "middleType", "endpointType", "labelPropertySpec", 
		"labelSpec", "propertySpec", "properties", "property", "propertyType", 
		"key", "labelName", "typeName", "dash", "rightArrowHead"
	];


	pub const _LITERAL_NAMES: [Option<&'static str>;51] = [
		None, Some("';'"), Some("'{'"), Some("'}'"), Some("','"), Some("'('"), 
		Some("')'"), Some("'['"), Some("']'"), Some("':'"), Some("'-'"), Some("'\u{00AD}'"), 
		Some("'\u{2010}'"), Some("'\u{2011}'"), Some("'\u{2012}'"), Some("'\u{2013}'"), 
		Some("'\u{2014}'"), Some("'\u{2015}'"), Some("'\u{2212}'"), Some("'\u{FE58}'"), 
		Some("'\u{FE63}'"), Some("'\u{FF0D}'"), Some("'>'"), Some("'\u{27E9}'"), 
		Some("'\u{3009}'"), Some("'\u{FE65}'"), Some("'\u{FF1E}'"), None, None, 
		None, None, None, None, None, None, None, None, None, None, Some("'|'"), 
		Some("'&'"), Some("'?'"), None, None, None, None, None, None, None, None, 
		Some("'0'")
	];
	pub const _SYMBOLIC_NAMES: [Option<&'static str>;51]  = [
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, None, None, None, None, None, None, None, None, None, 
		None, None, None, Some("CREATE"), Some("NODE"), Some("EDGE"), Some("OPEN"), 
		Some("OPTIONAL"), Some("TYPE"), Some("GRAPH"), Some("STRICT"), Some("LOOSE"), 
		Some("ABSTRACT"), Some("IMPORTS"), Some("SP"), Some("OR"), Some("AND"), 
		Some("QUESTION"), Some("WHITESPACE"), Some("StringLiteral"), Some("EscapedChar"), 
		Some("HexDigit"), Some("Digit"), Some("NonZeroDigit"), Some("NonZeroOctDigit"), 
		Some("HexLetter"), Some("ZeroDigit")
	];
	lazy_static!{
	    static ref _shared_context_cache: Arc<PredictionContextCache> = Arc::new(PredictionContextCache::new());
		static ref VOCABULARY: Box<dyn Vocabulary> = Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None));
	}


type BaseParserType<'input, I> =
	BaseParser<'input,pgsParserExt<'input>, I, pgsParserContextType , dyn pgsListener<'input> + 'input >;

type TokenType<'input> = <LocalTokenFactory<'input> as TokenFactory<'input>>::Tok;
pub type LocalTokenFactory<'input> = CommonTokenFactory;

pub type pgsTreeWalker<'input,'a> =
	ParseTreeWalker<'input, 'a, pgsParserContextType , dyn pgsListener<'input> + 'a>;

/// Parser for pgs grammar
pub struct pgsParser<'input,I,H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	base:BaseParserType<'input,I>,
	interpreter:Arc<ParserATNSimulator>,
	_shared_context_cache: Box<PredictionContextCache>,
    pub err_handler: H,
}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn get_serialized_atn() -> &'static str { _serializedATN }

    pub fn set_error_strategy(&mut self, strategy: H) {
        self.err_handler = strategy
    }

    pub fn with_strategy(input: I, strategy: H) -> Self {
		antlr_rust::recognizer::check_version("0","3");
		let interpreter = Arc::new(ParserATNSimulator::new(
			_ATN.clone(),
			_decision_to_DFA.clone(),
			_shared_context_cache.clone(),
		));
		Self {
			base: BaseParser::new_base_parser(
				input,
				Arc::clone(&interpreter),
				pgsParserExt{
					_pd: Default::default(),
				}
			),
			interpreter,
            _shared_context_cache: Box::new(PredictionContextCache::new()),
            err_handler: strategy,
        }
    }

}

type DynStrategy<'input,I> = Box<dyn ErrorStrategy<'input,BaseParserType<'input,I>> + 'input>;

impl<'input, I> pgsParser<'input, I, DynStrategy<'input,I>>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn with_dyn_strategy(input: I) -> Self{
    	Self::with_strategy(input,Box::new(DefaultErrorStrategy::new()))
    }
}

impl<'input, I> pgsParser<'input, I, DefaultErrorStrategy<'input,pgsParserContextType>>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn new(input: I) -> Self{
    	Self::with_strategy(input,DefaultErrorStrategy::new())
    }
}

/// Trait for monomorphized trait object that corresponds to the nodes of parse tree generated for pgsParser
pub trait pgsParserContext<'input>:
	for<'x> Listenable<dyn pgsListener<'input> + 'x > + 
	for<'x> Visitable<dyn pgsVisitor<'input> + 'x > + 
	ParserRuleContext<'input, TF=LocalTokenFactory<'input>, Ctx=pgsParserContextType>
{}

antlr_rust::coerce_from!{ 'input : pgsParserContext<'input> }

impl<'input, 'x, T> VisitableDyn<T> for dyn pgsParserContext<'input> + 'input
where
    T: pgsVisitor<'input> + 'x,
{
    fn accept_dyn(&self, visitor: &mut T) {
        self.accept(visitor as &mut (dyn pgsVisitor<'input> + 'x))
    }
}

impl<'input> pgsParserContext<'input> for TerminalNode<'input,pgsParserContextType> {}
impl<'input> pgsParserContext<'input> for ErrorNode<'input,pgsParserContextType> {}

antlr_rust::tid! { impl<'input> TidAble<'input> for dyn pgsParserContext<'input> + 'input }

antlr_rust::tid! { impl<'input> TidAble<'input> for dyn pgsListener<'input> + 'input }

pub struct pgsParserContextType;
antlr_rust::tid!{pgsParserContextType}

impl<'input> ParserNodeType<'input> for pgsParserContextType{
	type TF = LocalTokenFactory<'input>;
	type Type = dyn pgsParserContext<'input> + 'input;
}

impl<'input, I, H> Deref for pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
    type Target = BaseParserType<'input,I>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl<'input, I, H> DerefMut for pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

pub struct pgsParserExt<'input>{
	_pd: PhantomData<&'input str>,
}

impl<'input> pgsParserExt<'input>{
}
antlr_rust::tid! { pgsParserExt<'a> }

impl<'input> TokenAware<'input> for pgsParserExt<'input>{
	type TF = LocalTokenFactory<'input>;
}

impl<'input,I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>> ParserRecog<'input, BaseParserType<'input,I>> for pgsParserExt<'input>{}

impl<'input,I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>> Actions<'input, BaseParserType<'input,I>> for pgsParserExt<'input>{
	fn get_grammar_file_name(&self) -> & str{ "pgs.g4"}

   	fn get_rule_names(&self) -> &[& str] {&ruleNames}

   	fn get_vocabulary(&self) -> &dyn Vocabulary { &**VOCABULARY }
	fn sempred(_localctx: Option<&(dyn pgsParserContext<'input> + 'input)>, rule_index: isize, pred_index: isize,
			   recog:&mut BaseParserType<'input,I>
	)->bool{
		match rule_index {
					15 => pgsParser::<'input,I,_>::labelSpec_sempred(_localctx.and_then(|x|x.downcast_ref()), pred_index, recog),
			_ => true
		}
	}
}

impl<'input, I> pgsParser<'input, I, DefaultErrorStrategy<'input,pgsParserContextType>>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	fn labelSpec_sempred(_localctx: Option<&LabelSpecContext<'input>>, pred_index:isize,
						recog:&mut <Self as Deref>::Target
		) -> bool {
		match pred_index {
				0=>{
					recog.precpred(None, 4)
				}
				1=>{
					recog.precpred(None, 3)
				}
				2=>{
					recog.precpred(None, 5)
				}
			_ => true
		}
	}
}
//------------------- pgs ----------------
pub type PgsContextAll<'input> = PgsContext<'input>;


pub type PgsContext<'input> = BaseParserRuleContext<'input,PgsContextExt<'input>>;

#[derive(Clone)]
pub struct PgsContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for PgsContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for PgsContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_pgs(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_pgs(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for PgsContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_pgs(self);
	}
}

impl<'input> CustomRuleContext<'input> for PgsContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_pgs }
	//fn type_rule_index() -> usize where Self: Sized { RULE_pgs }
}
antlr_rust::tid!{PgsContextExt<'a>}

impl<'input> PgsContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<PgsContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PgsContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait PgsContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<PgsContextExt<'input>>{

fn createType_all(&self) ->  Vec<Rc<CreateTypeContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn createType(&self, i: usize) -> Option<Rc<CreateTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves first TerminalNode corresponding to token EOF
/// Returns `None` if there is no child corresponding to token EOF
fn EOF(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(EOF, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> PgsContextAttrs<'input> for PgsContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn pgs(&mut self,)
	-> Result<Rc<PgsContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PgsContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 0, RULE_pgs);
        let mut _localctx: Rc<PgsContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: isize;
			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(51);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(50);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule createType*/
			recog.base.set_state(53);
			recog.createType()?;

			recog.base.set_state(66);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(4,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					{
					{
					recog.base.set_state(55);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(1,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(54);
							recog.base.match_token(SP,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					recog.base.set_state(58);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==T__0 {
						{
						recog.base.set_state(57);
						recog.base.match_token(T__0,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(61);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(60);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule createType*/
					recog.base.set_state(63);
					recog.createType()?;

					}
					} 
				}
				recog.base.set_state(68);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(4,&mut recog.base)?;
			}
			recog.base.set_state(76);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(7,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(70);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(69);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(72);
					recog.base.match_token(T__0,&mut recog.err_handler)?;

					recog.base.set_state(74);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(6,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(73);
							recog.base.match_token(SP,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					}
				}

				_ => {}
			}
			recog.base.set_state(79);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(78);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(81);
			recog.base.match_token(EOF,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- createType ----------------
pub type CreateTypeContextAll<'input> = CreateTypeContext<'input>;


pub type CreateTypeContext<'input> = BaseParserRuleContext<'input,CreateTypeContextExt<'input>>;

#[derive(Clone)]
pub struct CreateTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for CreateTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for CreateTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_createType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_createType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for CreateTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_createType(self);
	}
}

impl<'input> CustomRuleContext<'input> for CreateTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_createType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_createType }
}
antlr_rust::tid!{CreateTypeContextExt<'a>}

impl<'input> CreateTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<CreateTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CreateTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait CreateTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<CreateTypeContextExt<'input>>{

fn createNodeType(&self) -> Option<Rc<CreateNodeTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn createEdgeType(&self) -> Option<Rc<CreateEdgeTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn createGraphType(&self) -> Option<Rc<CreateGraphTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> CreateTypeContextAttrs<'input> for CreateTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn createType(&mut self,)
	-> Result<Rc<CreateTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CreateTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 2, RULE_createType);
        let mut _localctx: Rc<CreateTypeContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(86);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(9,&mut recog.base)? {
				1 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 1);
					recog.base.enter_outer_alt(None, 1);
					{
					/*InvokeRule createNodeType*/
					recog.base.set_state(83);
					recog.createNodeType()?;

					}
				}
			,
				2 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 2);
					recog.base.enter_outer_alt(None, 2);
					{
					/*InvokeRule createEdgeType*/
					recog.base.set_state(84);
					recog.createEdgeType()?;

					}
				}
			,
				3 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 3);
					recog.base.enter_outer_alt(None, 3);
					{
					/*InvokeRule createGraphType*/
					recog.base.set_state(85);
					recog.createGraphType()?;

					}
				}

				_ => {}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- createNodeType ----------------
pub type CreateNodeTypeContextAll<'input> = CreateNodeTypeContext<'input>;


pub type CreateNodeTypeContext<'input> = BaseParserRuleContext<'input,CreateNodeTypeContextExt<'input>>;

#[derive(Clone)]
pub struct CreateNodeTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for CreateNodeTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for CreateNodeTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_createNodeType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_createNodeType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for CreateNodeTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_createNodeType(self);
	}
}

impl<'input> CustomRuleContext<'input> for CreateNodeTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_createNodeType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_createNodeType }
}
antlr_rust::tid!{CreateNodeTypeContextExt<'a>}

impl<'input> CreateNodeTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<CreateNodeTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CreateNodeTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait CreateNodeTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<CreateNodeTypeContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token CREATE
/// Returns `None` if there is no child corresponding to token CREATE
fn CREATE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(CREATE, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
/// Retrieves first TerminalNode corresponding to token NODE
/// Returns `None` if there is no child corresponding to token NODE
fn NODE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(NODE, 0)
}
/// Retrieves first TerminalNode corresponding to token TYPE
/// Returns `None` if there is no child corresponding to token TYPE
fn TYPE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(TYPE, 0)
}
fn nodeType(&self) -> Option<Rc<NodeTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token ABSTRACT
/// Returns `None` if there is no child corresponding to token ABSTRACT
fn ABSTRACT(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(ABSTRACT, 0)
}

}

impl<'input> CreateNodeTypeContextAttrs<'input> for CreateNodeTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn createNodeType(&mut self,)
	-> Result<Rc<CreateNodeTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CreateNodeTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 4, RULE_createNodeType);
        let mut _localctx: Rc<CreateNodeTypeContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(88);
			recog.base.match_token(CREATE,&mut recog.err_handler)?;

			recog.base.set_state(89);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(90);
			recog.base.match_token(NODE,&mut recog.err_handler)?;

			recog.base.set_state(91);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(92);
			recog.base.match_token(TYPE,&mut recog.err_handler)?;

			recog.base.set_state(93);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(96);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==ABSTRACT {
				{
				recog.base.set_state(94);
				recog.base.match_token(ABSTRACT,&mut recog.err_handler)?;

				recog.base.set_state(95);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule nodeType*/
			recog.base.set_state(98);
			recog.nodeType()?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- createEdgeType ----------------
pub type CreateEdgeTypeContextAll<'input> = CreateEdgeTypeContext<'input>;


pub type CreateEdgeTypeContext<'input> = BaseParserRuleContext<'input,CreateEdgeTypeContextExt<'input>>;

#[derive(Clone)]
pub struct CreateEdgeTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for CreateEdgeTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for CreateEdgeTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_createEdgeType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_createEdgeType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for CreateEdgeTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_createEdgeType(self);
	}
}

impl<'input> CustomRuleContext<'input> for CreateEdgeTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_createEdgeType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_createEdgeType }
}
antlr_rust::tid!{CreateEdgeTypeContextExt<'a>}

impl<'input> CreateEdgeTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<CreateEdgeTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CreateEdgeTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait CreateEdgeTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<CreateEdgeTypeContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token CREATE
/// Returns `None` if there is no child corresponding to token CREATE
fn CREATE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(CREATE, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
/// Retrieves first TerminalNode corresponding to token EDGE
/// Returns `None` if there is no child corresponding to token EDGE
fn EDGE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(EDGE, 0)
}
/// Retrieves first TerminalNode corresponding to token TYPE
/// Returns `None` if there is no child corresponding to token TYPE
fn TYPE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(TYPE, 0)
}
fn edgeType(&self) -> Option<Rc<EdgeTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token ABSTRACT
/// Returns `None` if there is no child corresponding to token ABSTRACT
fn ABSTRACT(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(ABSTRACT, 0)
}

}

impl<'input> CreateEdgeTypeContextAttrs<'input> for CreateEdgeTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn createEdgeType(&mut self,)
	-> Result<Rc<CreateEdgeTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CreateEdgeTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 6, RULE_createEdgeType);
        let mut _localctx: Rc<CreateEdgeTypeContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(100);
			recog.base.match_token(CREATE,&mut recog.err_handler)?;

			recog.base.set_state(101);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(102);
			recog.base.match_token(EDGE,&mut recog.err_handler)?;

			recog.base.set_state(103);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(104);
			recog.base.match_token(TYPE,&mut recog.err_handler)?;

			recog.base.set_state(105);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(108);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==ABSTRACT {
				{
				recog.base.set_state(106);
				recog.base.match_token(ABSTRACT,&mut recog.err_handler)?;

				recog.base.set_state(107);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule edgeType*/
			recog.base.set_state(110);
			recog.edgeType()?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- createGraphType ----------------
pub type CreateGraphTypeContextAll<'input> = CreateGraphTypeContext<'input>;


pub type CreateGraphTypeContext<'input> = BaseParserRuleContext<'input,CreateGraphTypeContextExt<'input>>;

#[derive(Clone)]
pub struct CreateGraphTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for CreateGraphTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for CreateGraphTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_createGraphType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_createGraphType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for CreateGraphTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_createGraphType(self);
	}
}

impl<'input> CustomRuleContext<'input> for CreateGraphTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_createGraphType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_createGraphType }
}
antlr_rust::tid!{CreateGraphTypeContextExt<'a>}

impl<'input> CreateGraphTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<CreateGraphTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,CreateGraphTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait CreateGraphTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<CreateGraphTypeContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token CREATE
/// Returns `None` if there is no child corresponding to token CREATE
fn CREATE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(CREATE, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
/// Retrieves first TerminalNode corresponding to token GRAPH
/// Returns `None` if there is no child corresponding to token GRAPH
fn GRAPH(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(GRAPH, 0)
}
/// Retrieves first TerminalNode corresponding to token TYPE
/// Returns `None` if there is no child corresponding to token TYPE
fn TYPE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(TYPE, 0)
}
fn graphType(&self) -> Option<Rc<GraphTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> CreateGraphTypeContextAttrs<'input> for CreateGraphTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn createGraphType(&mut self,)
	-> Result<Rc<CreateGraphTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = CreateGraphTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 8, RULE_createGraphType);
        let mut _localctx: Rc<CreateGraphTypeContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(112);
			recog.base.match_token(CREATE,&mut recog.err_handler)?;

			recog.base.set_state(113);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(114);
			recog.base.match_token(GRAPH,&mut recog.err_handler)?;

			recog.base.set_state(115);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			recog.base.set_state(116);
			recog.base.match_token(TYPE,&mut recog.err_handler)?;

			recog.base.set_state(117);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			/*InvokeRule graphType*/
			recog.base.set_state(118);
			recog.graphType()?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- graphType ----------------
pub type GraphTypeContextAll<'input> = GraphTypeContext<'input>;


pub type GraphTypeContext<'input> = BaseParserRuleContext<'input,GraphTypeContextExt<'input>>;

#[derive(Clone)]
pub struct GraphTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for GraphTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for GraphTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_graphType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_graphType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for GraphTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_graphType(self);
	}
}

impl<'input> CustomRuleContext<'input> for GraphTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_graphType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_graphType }
}
antlr_rust::tid!{GraphTypeContextExt<'a>}

impl<'input> GraphTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<GraphTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,GraphTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait GraphTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<GraphTypeContextExt<'input>>{

fn typeName(&self) -> Option<Rc<TypeNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
fn typeForm(&self) -> Option<Rc<TypeFormContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn graphTypeDefinition(&self) -> Option<Rc<GraphTypeDefinitionContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> GraphTypeContextAttrs<'input> for GraphTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn graphType(&mut self,)
	-> Result<Rc<GraphTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = GraphTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 10, RULE_graphType);
        let mut _localctx: Rc<GraphTypeContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			/*InvokeRule typeName*/
			recog.base.set_state(120);
			recog.typeName()?;

			recog.base.set_state(121);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			/*InvokeRule typeForm*/
			recog.base.set_state(122);
			recog.typeForm()?;

			recog.base.set_state(124);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(12,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(123);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			/*InvokeRule graphTypeDefinition*/
			recog.base.set_state(126);
			recog.graphTypeDefinition()?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- typeForm ----------------
pub type TypeFormContextAll<'input> = TypeFormContext<'input>;


pub type TypeFormContext<'input> = BaseParserRuleContext<'input,TypeFormContextExt<'input>>;

#[derive(Clone)]
pub struct TypeFormContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for TypeFormContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for TypeFormContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_typeForm(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_typeForm(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for TypeFormContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_typeForm(self);
	}
}

impl<'input> CustomRuleContext<'input> for TypeFormContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_typeForm }
	//fn type_rule_index() -> usize where Self: Sized { RULE_typeForm }
}
antlr_rust::tid!{TypeFormContextExt<'a>}

impl<'input> TypeFormContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<TypeFormContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,TypeFormContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait TypeFormContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<TypeFormContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token STRICT
/// Returns `None` if there is no child corresponding to token STRICT
fn STRICT(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(STRICT, 0)
}
/// Retrieves first TerminalNode corresponding to token LOOSE
/// Returns `None` if there is no child corresponding to token LOOSE
fn LOOSE(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(LOOSE, 0)
}

}

impl<'input> TypeFormContextAttrs<'input> for TypeFormContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn typeForm(&mut self,)
	-> Result<Rc<TypeFormContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = TypeFormContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 12, RULE_typeForm);
        let mut _localctx: Rc<TypeFormContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(128);
			_la = recog.base.input.la(1);
			if { !(_la==STRICT || _la==LOOSE) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- graphTypeDefinition ----------------
pub type GraphTypeDefinitionContextAll<'input> = GraphTypeDefinitionContext<'input>;


pub type GraphTypeDefinitionContext<'input> = BaseParserRuleContext<'input,GraphTypeDefinitionContextExt<'input>>;

#[derive(Clone)]
pub struct GraphTypeDefinitionContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for GraphTypeDefinitionContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for GraphTypeDefinitionContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_graphTypeDefinition(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_graphTypeDefinition(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for GraphTypeDefinitionContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_graphTypeDefinition(self);
	}
}

impl<'input> CustomRuleContext<'input> for GraphTypeDefinitionContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_graphTypeDefinition }
	//fn type_rule_index() -> usize where Self: Sized { RULE_graphTypeDefinition }
}
antlr_rust::tid!{GraphTypeDefinitionContextExt<'a>}

impl<'input> GraphTypeDefinitionContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<GraphTypeDefinitionContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,GraphTypeDefinitionContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait GraphTypeDefinitionContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<GraphTypeDefinitionContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token IMPORTS
/// Returns `None` if there is no child corresponding to token IMPORTS
fn IMPORTS(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(IMPORTS, 0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
fn typeName(&self) -> Option<Rc<TypeNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn elementTypes(&self) -> Option<Rc<ElementTypesContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> GraphTypeDefinitionContextAttrs<'input> for GraphTypeDefinitionContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn graphTypeDefinition(&mut self,)
	-> Result<Rc<GraphTypeDefinitionContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = GraphTypeDefinitionContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 14, RULE_graphTypeDefinition);
        let mut _localctx: Rc<GraphTypeDefinitionContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(133);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==IMPORTS {
				{
				recog.base.set_state(130);
				recog.base.match_token(IMPORTS,&mut recog.err_handler)?;

				recog.base.set_state(131);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				/*InvokeRule typeName*/
				recog.base.set_state(132);
				recog.typeName()?;

				}
			}

			recog.base.set_state(136);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(135);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(138);
			recog.base.match_token(T__1,&mut recog.err_handler)?;

			recog.base.set_state(140);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(15,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(139);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			recog.base.set_state(143);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==T__4 || _la==StringLiteral {
				{
				/*InvokeRule elementTypes*/
				recog.base.set_state(142);
				recog.elementTypes()?;

				}
			}

			recog.base.set_state(146);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(145);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(148);
			recog.base.match_token(T__2,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- elementTypes ----------------
pub type ElementTypesContextAll<'input> = ElementTypesContext<'input>;


pub type ElementTypesContext<'input> = BaseParserRuleContext<'input,ElementTypesContextExt<'input>>;

#[derive(Clone)]
pub struct ElementTypesContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for ElementTypesContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for ElementTypesContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_elementTypes(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_elementTypes(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for ElementTypesContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_elementTypes(self);
	}
}

impl<'input> CustomRuleContext<'input> for ElementTypesContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_elementTypes }
	//fn type_rule_index() -> usize where Self: Sized { RULE_elementTypes }
}
antlr_rust::tid!{ElementTypesContextExt<'a>}

impl<'input> ElementTypesContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<ElementTypesContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ElementTypesContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait ElementTypesContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<ElementTypesContextExt<'input>>{

fn elementType_all(&self) ->  Vec<Rc<ElementTypeContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn elementType(&self, i: usize) -> Option<Rc<ElementTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> ElementTypesContextAttrs<'input> for ElementTypesContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn elementTypes(&mut self,)
	-> Result<Rc<ElementTypesContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ElementTypesContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 16, RULE_elementTypes);
        let mut _localctx: Rc<ElementTypesContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: isize;
			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			/*InvokeRule elementType*/
			recog.base.set_state(150);
			recog.elementType()?;

			recog.base.set_state(161);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(20,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					{
					{
					recog.base.set_state(152);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(151);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(154);
					recog.base.match_token(T__3,&mut recog.err_handler)?;

					recog.base.set_state(156);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(155);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule elementType*/
					recog.base.set_state(158);
					recog.elementType()?;

					}
					} 
				}
				recog.base.set_state(163);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(20,&mut recog.base)?;
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- elementType ----------------
pub type ElementTypeContextAll<'input> = ElementTypeContext<'input>;


pub type ElementTypeContext<'input> = BaseParserRuleContext<'input,ElementTypeContextExt<'input>>;

#[derive(Clone)]
pub struct ElementTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for ElementTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for ElementTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_elementType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_elementType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for ElementTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_elementType(self);
	}
}

impl<'input> CustomRuleContext<'input> for ElementTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_elementType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_elementType }
}
antlr_rust::tid!{ElementTypeContextExt<'a>}

impl<'input> ElementTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<ElementTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ElementTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait ElementTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<ElementTypeContextExt<'input>>{

fn typeName(&self) -> Option<Rc<TypeNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn nodeType(&self) -> Option<Rc<NodeTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn edgeType(&self) -> Option<Rc<EdgeTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> ElementTypeContextAttrs<'input> for ElementTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn elementType(&mut self,)
	-> Result<Rc<ElementTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ElementTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 18, RULE_elementType);
        let mut _localctx: Rc<ElementTypeContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(167);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(21,&mut recog.base)? {
				1 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 1);
					recog.base.enter_outer_alt(None, 1);
					{
					/*InvokeRule typeName*/
					recog.base.set_state(164);
					recog.typeName()?;

					}
				}
			,
				2 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 2);
					recog.base.enter_outer_alt(None, 2);
					{
					/*InvokeRule nodeType*/
					recog.base.set_state(165);
					recog.nodeType()?;

					}
				}
			,
				3 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 3);
					recog.base.enter_outer_alt(None, 3);
					{
					/*InvokeRule edgeType*/
					recog.base.set_state(166);
					recog.edgeType()?;

					}
				}

				_ => {}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- nodeType ----------------
pub type NodeTypeContextAll<'input> = NodeTypeContext<'input>;


pub type NodeTypeContext<'input> = BaseParserRuleContext<'input,NodeTypeContextExt<'input>>;

#[derive(Clone)]
pub struct NodeTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for NodeTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for NodeTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_nodeType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_nodeType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for NodeTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_nodeType(self);
	}
}

impl<'input> CustomRuleContext<'input> for NodeTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_nodeType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_nodeType }
}
antlr_rust::tid!{NodeTypeContextExt<'a>}

impl<'input> NodeTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<NodeTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,NodeTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait NodeTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<NodeTypeContextExt<'input>>{

fn typeName(&self) -> Option<Rc<TypeNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn labelPropertySpec(&self) -> Option<Rc<LabelPropertySpecContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> NodeTypeContextAttrs<'input> for NodeTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn nodeType(&mut self,)
	-> Result<Rc<NodeTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = NodeTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 20, RULE_nodeType);
        let mut _localctx: Rc<NodeTypeContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(169);
			recog.base.match_token(T__4,&mut recog.err_handler)?;

			recog.base.set_state(171);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(170);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule typeName*/
			recog.base.set_state(173);
			recog.typeName()?;

			recog.base.set_state(175);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(23,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(174);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			/*InvokeRule labelPropertySpec*/
			recog.base.set_state(177);
			recog.labelPropertySpec()?;

			recog.base.set_state(179);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(178);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(181);
			recog.base.match_token(T__5,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- edgeType ----------------
pub type EdgeTypeContextAll<'input> = EdgeTypeContext<'input>;


pub type EdgeTypeContext<'input> = BaseParserRuleContext<'input,EdgeTypeContextExt<'input>>;

#[derive(Clone)]
pub struct EdgeTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for EdgeTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for EdgeTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_edgeType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_edgeType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for EdgeTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_edgeType(self);
	}
}

impl<'input> CustomRuleContext<'input> for EdgeTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_edgeType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_edgeType }
}
antlr_rust::tid!{EdgeTypeContextExt<'a>}

impl<'input> EdgeTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<EdgeTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,EdgeTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait EdgeTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<EdgeTypeContextExt<'input>>{

fn endpointType_all(&self) ->  Vec<Rc<EndpointTypeContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn endpointType(&self, i: usize) -> Option<Rc<EndpointTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn dash_all(&self) ->  Vec<Rc<DashContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn dash(&self, i: usize) -> Option<Rc<DashContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn middleType(&self) -> Option<Rc<MiddleTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn rightArrowHead(&self) -> Option<Rc<RightArrowHeadContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> EdgeTypeContextAttrs<'input> for EdgeTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn edgeType(&mut self,)
	-> Result<Rc<EdgeTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = EdgeTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 22, RULE_edgeType);
        let mut _localctx: Rc<EdgeTypeContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			/*InvokeRule endpointType*/
			recog.base.set_state(183);
			recog.endpointType()?;

			recog.base.set_state(185);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(184);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule dash*/
			recog.base.set_state(187);
			recog.dash()?;

			recog.base.set_state(189);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(188);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule middleType*/
			recog.base.set_state(191);
			recog.middleType()?;

			recog.base.set_state(193);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(192);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule dash*/
			recog.base.set_state(195);
			recog.dash()?;

			/*InvokeRule rightArrowHead*/
			recog.base.set_state(196);
			recog.rightArrowHead()?;

			recog.base.set_state(198);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(197);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule endpointType*/
			recog.base.set_state(200);
			recog.endpointType()?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- middleType ----------------
pub type MiddleTypeContextAll<'input> = MiddleTypeContext<'input>;


pub type MiddleTypeContext<'input> = BaseParserRuleContext<'input,MiddleTypeContextExt<'input>>;

#[derive(Clone)]
pub struct MiddleTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for MiddleTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for MiddleTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_middleType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_middleType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for MiddleTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_middleType(self);
	}
}

impl<'input> CustomRuleContext<'input> for MiddleTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_middleType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_middleType }
}
antlr_rust::tid!{MiddleTypeContextExt<'a>}

impl<'input> MiddleTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<MiddleTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,MiddleTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait MiddleTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<MiddleTypeContextExt<'input>>{

fn typeName(&self) -> Option<Rc<TypeNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn labelPropertySpec(&self) -> Option<Rc<LabelPropertySpecContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> MiddleTypeContextAttrs<'input> for MiddleTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn middleType(&mut self,)
	-> Result<Rc<MiddleTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = MiddleTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 24, RULE_middleType);
        let mut _localctx: Rc<MiddleTypeContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(202);
			recog.base.match_token(T__6,&mut recog.err_handler)?;

			recog.base.set_state(204);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(203);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule typeName*/
			recog.base.set_state(206);
			recog.typeName()?;

			recog.base.set_state(208);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(30,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(207);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			/*InvokeRule labelPropertySpec*/
			recog.base.set_state(210);
			recog.labelPropertySpec()?;

			recog.base.set_state(212);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(211);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(214);
			recog.base.match_token(T__7,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- endpointType ----------------
pub type EndpointTypeContextAll<'input> = EndpointTypeContext<'input>;


pub type EndpointTypeContext<'input> = BaseParserRuleContext<'input,EndpointTypeContextExt<'input>>;

#[derive(Clone)]
pub struct EndpointTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for EndpointTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for EndpointTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_endpointType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_endpointType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for EndpointTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_endpointType(self);
	}
}

impl<'input> CustomRuleContext<'input> for EndpointTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_endpointType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_endpointType }
}
antlr_rust::tid!{EndpointTypeContextExt<'a>}

impl<'input> EndpointTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<EndpointTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,EndpointTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait EndpointTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<EndpointTypeContextExt<'input>>{

fn labelPropertySpec(&self) -> Option<Rc<LabelPropertySpecContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> EndpointTypeContextAttrs<'input> for EndpointTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn endpointType(&mut self,)
	-> Result<Rc<EndpointTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = EndpointTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 26, RULE_endpointType);
        let mut _localctx: Rc<EndpointTypeContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(216);
			recog.base.match_token(T__4,&mut recog.err_handler)?;

			recog.base.set_state(218);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(32,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(217);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			/*InvokeRule labelPropertySpec*/
			recog.base.set_state(220);
			recog.labelPropertySpec()?;

			recog.base.set_state(222);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==SP {
				{
				recog.base.set_state(221);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(224);
			recog.base.match_token(T__5,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- labelPropertySpec ----------------
pub type LabelPropertySpecContextAll<'input> = LabelPropertySpecContext<'input>;


pub type LabelPropertySpecContext<'input> = BaseParserRuleContext<'input,LabelPropertySpecContextExt<'input>>;

#[derive(Clone)]
pub struct LabelPropertySpecContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for LabelPropertySpecContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for LabelPropertySpecContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_labelPropertySpec(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_labelPropertySpec(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for LabelPropertySpecContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_labelPropertySpec(self);
	}
}

impl<'input> CustomRuleContext<'input> for LabelPropertySpecContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_labelPropertySpec }
	//fn type_rule_index() -> usize where Self: Sized { RULE_labelPropertySpec }
}
antlr_rust::tid!{LabelPropertySpecContextExt<'a>}

impl<'input> LabelPropertySpecContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<LabelPropertySpecContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,LabelPropertySpecContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait LabelPropertySpecContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<LabelPropertySpecContextExt<'input>>{

fn labelSpec(&self) -> Option<Rc<LabelSpecContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
/// Retrieves first TerminalNode corresponding to token OPEN
/// Returns `None` if there is no child corresponding to token OPEN
fn OPEN(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(OPEN, 0)
}
fn propertySpec(&self) -> Option<Rc<PropertySpecContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> LabelPropertySpecContextAttrs<'input> for LabelPropertySpecContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn labelPropertySpec(&mut self,)
	-> Result<Rc<LabelPropertySpecContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = LabelPropertySpecContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 28, RULE_labelPropertySpec);
        let mut _localctx: Rc<LabelPropertySpecContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(231);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==T__8 {
				{
				recog.base.set_state(226);
				recog.base.match_token(T__8,&mut recog.err_handler)?;

				recog.base.set_state(228);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				if _la==SP {
					{
					recog.base.set_state(227);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				/*InvokeRule labelSpec*/
				recog.base.set_state(230);
				recog.labelSpec_rec(0)?;

				}
			}

			recog.base.set_state(234);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(36,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(233);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			recog.base.set_state(237);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==OPEN {
				{
				recog.base.set_state(236);
				recog.base.match_token(OPEN,&mut recog.err_handler)?;

				}
			}

			recog.base.set_state(240);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(38,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(239);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			recog.base.set_state(243);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==T__1 {
				{
				/*InvokeRule propertySpec*/
				recog.base.set_state(242);
				recog.propertySpec()?;

				}
			}

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- labelSpec ----------------
pub type LabelSpecContextAll<'input> = LabelSpecContext<'input>;


pub type LabelSpecContext<'input> = BaseParserRuleContext<'input,LabelSpecContextExt<'input>>;

#[derive(Clone)]
pub struct LabelSpecContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for LabelSpecContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for LabelSpecContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_labelSpec(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_labelSpec(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for LabelSpecContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_labelSpec(self);
	}
}

impl<'input> CustomRuleContext<'input> for LabelSpecContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_labelSpec }
	//fn type_rule_index() -> usize where Self: Sized { RULE_labelSpec }
}
antlr_rust::tid!{LabelSpecContextExt<'a>}

impl<'input> LabelSpecContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<LabelSpecContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,LabelSpecContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait LabelSpecContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<LabelSpecContextExt<'input>>{

fn labelSpec_all(&self) ->  Vec<Rc<LabelSpecContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn labelSpec(&self, i: usize) -> Option<Rc<LabelSpecContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
fn labelName(&self) -> Option<Rc<LabelNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn typeName(&self) -> Option<Rc<TypeNameContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token OR
/// Returns `None` if there is no child corresponding to token OR
fn OR(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(OR, 0)
}
/// Retrieves first TerminalNode corresponding to token AND
/// Returns `None` if there is no child corresponding to token AND
fn AND(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(AND, 0)
}
/// Retrieves first TerminalNode corresponding to token QUESTION
/// Returns `None` if there is no child corresponding to token QUESTION
fn QUESTION(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(QUESTION, 0)
}

}

impl<'input> LabelSpecContextAttrs<'input> for LabelSpecContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn  labelSpec(&mut self,)
	-> Result<Rc<LabelSpecContextAll<'input>>,ANTLRError> {
		self.labelSpec_rec(0)
	}

	fn labelSpec_rec(&mut self, _p: isize)
	-> Result<Rc<LabelSpecContextAll<'input>>,ANTLRError> {
		let recog = self;
		let _parentctx = recog.ctx.take();
		let _parentState = recog.base.get_state();
		let mut _localctx = LabelSpecContextExt::new(_parentctx.clone(), recog.base.get_state());
		recog.base.enter_recursion_rule(_localctx.clone(), 30, RULE_labelSpec, _p);
	    let mut _localctx: Rc<LabelSpecContextAll> = _localctx;
        let mut _prevctx = _localctx.clone();
		let _startState = 30;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {
			let mut _alt: isize;
			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(268);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(44,&mut recog.base)? {
				1 =>{
					{
					recog.base.set_state(246);
					recog.base.match_token(T__4,&mut recog.err_handler)?;

					recog.base.set_state(248);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(247);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule labelSpec*/
					recog.base.set_state(250);
					recog.labelSpec_rec(0)?;

					recog.base.set_state(252);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(251);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(254);
					recog.base.match_token(T__5,&mut recog.err_handler)?;

					}
				}
			,
				2 =>{
					{
					recog.base.set_state(256);
					recog.base.match_token(T__6,&mut recog.err_handler)?;

					recog.base.set_state(258);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(257);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule labelSpec*/
					recog.base.set_state(260);
					recog.labelSpec_rec(0)?;

					recog.base.set_state(262);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(261);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(264);
					recog.base.match_token(T__7,&mut recog.err_handler)?;

					}
				}
			,
				3 =>{
					{
					/*InvokeRule labelName*/
					recog.base.set_state(266);
					recog.labelName()?;

					}
				}
			,
				4 =>{
					{
					/*InvokeRule typeName*/
					recog.base.set_state(267);
					recog.typeName()?;

					}
				}

				_ => {}
			}

			let tmp = recog.input.lt(-1).cloned();
			recog.ctx.as_ref().unwrap().set_stop(tmp);
			recog.base.set_state(295);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(51,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					recog.trigger_exit_rule_event();
					_prevctx = _localctx.clone();
					{
					recog.base.set_state(293);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(50,&mut recog.base)? {
						1 =>{
							{
							/*recRuleAltStartAction*/
							let mut tmp = LabelSpecContextExt::new(_parentctx.clone(), _parentState);
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_labelSpec);
							_localctx = tmp;
							recog.base.set_state(270);
							if !({recog.precpred(None, 4)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 4)".to_owned()), None))?;
							}
							recog.base.set_state(272);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(271);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(274);
							recog.base.match_token(OR,&mut recog.err_handler)?;

							recog.base.set_state(276);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(275);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							/*InvokeRule labelSpec*/
							recog.base.set_state(278);
							recog.labelSpec_rec(5)?;

							}
						}
					,
						2 =>{
							{
							/*recRuleAltStartAction*/
							let mut tmp = LabelSpecContextExt::new(_parentctx.clone(), _parentState);
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_labelSpec);
							_localctx = tmp;
							recog.base.set_state(279);
							if !({recog.precpred(None, 3)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 3)".to_owned()), None))?;
							}
							recog.base.set_state(281);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(280);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(283);
							recog.base.match_token(AND,&mut recog.err_handler)?;

							recog.base.set_state(285);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(284);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							/*InvokeRule labelSpec*/
							recog.base.set_state(287);
							recog.labelSpec_rec(4)?;

							}
						}
					,
						3 =>{
							{
							/*recRuleAltStartAction*/
							let mut tmp = LabelSpecContextExt::new(_parentctx.clone(), _parentState);
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_labelSpec);
							_localctx = tmp;
							recog.base.set_state(288);
							if !({recog.precpred(None, 5)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 5)".to_owned()), None))?;
							}
							recog.base.set_state(290);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(289);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(292);
							recog.base.match_token(QUESTION,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					} 
				}
				recog.base.set_state(297);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(51,&mut recog.base)?;
			}
			}
			Ok(())
		})();
		match result {
		Ok(_) => {},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re)=>{
			//_localctx.exception = re;
			recog.err_handler.report_error(&mut recog.base, re);
	        recog.err_handler.recover(&mut recog.base, re)?;}
		}
		recog.base.unroll_recursion_context(_parentctx);

		Ok(_localctx)
	}
}
//------------------- propertySpec ----------------
pub type PropertySpecContextAll<'input> = PropertySpecContext<'input>;


pub type PropertySpecContext<'input> = BaseParserRuleContext<'input,PropertySpecContextExt<'input>>;

#[derive(Clone)]
pub struct PropertySpecContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for PropertySpecContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for PropertySpecContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_propertySpec(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_propertySpec(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for PropertySpecContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_propertySpec(self);
	}
}

impl<'input> CustomRuleContext<'input> for PropertySpecContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_propertySpec }
	//fn type_rule_index() -> usize where Self: Sized { RULE_propertySpec }
}
antlr_rust::tid!{PropertySpecContextExt<'a>}

impl<'input> PropertySpecContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<PropertySpecContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PropertySpecContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait PropertySpecContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<PropertySpecContextExt<'input>>{

fn properties(&self) -> Option<Rc<PropertiesContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
/// Retrieves first TerminalNode corresponding to token OPEN
/// Returns `None` if there is no child corresponding to token OPEN
fn OPEN(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(OPEN, 0)
}

}

impl<'input> PropertySpecContextAttrs<'input> for PropertySpecContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn propertySpec(&mut self,)
	-> Result<Rc<PropertySpecContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PropertySpecContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 32, RULE_propertySpec);
        let mut _localctx: Rc<PropertySpecContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(329);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(60,&mut recog.base)? {
				1 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 1);
					recog.base.enter_outer_alt(None, 1);
					{
					recog.base.set_state(298);
					recog.base.match_token(T__1,&mut recog.err_handler)?;

					recog.base.set_state(300);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(299);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule properties*/
					recog.base.set_state(302);
					recog.properties()?;

					recog.base.set_state(311);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(55,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(304);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(303);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(306);
							recog.base.match_token(T__3,&mut recog.err_handler)?;

							recog.base.set_state(308);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if _la==SP {
								{
								recog.base.set_state(307);
								recog.base.match_token(SP,&mut recog.err_handler)?;

								}
							}

							recog.base.set_state(310);
							recog.base.match_token(OPEN,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					recog.base.set_state(314);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(313);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(316);
					recog.base.match_token(T__2,&mut recog.err_handler)?;

					}
				}
			,
				2 =>{
					//recog.base.enter_outer_alt(_localctx.clone(), 2);
					recog.base.enter_outer_alt(None, 2);
					{
					recog.base.set_state(318);
					recog.base.match_token(T__1,&mut recog.err_handler)?;

					recog.base.set_state(320);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(57,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(319);
							recog.base.match_token(SP,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					recog.base.set_state(323);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==OPEN {
						{
						recog.base.set_state(322);
						recog.base.match_token(OPEN,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(326);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(325);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(328);
					recog.base.match_token(T__2,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- properties ----------------
pub type PropertiesContextAll<'input> = PropertiesContext<'input>;


pub type PropertiesContext<'input> = BaseParserRuleContext<'input,PropertiesContextExt<'input>>;

#[derive(Clone)]
pub struct PropertiesContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for PropertiesContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for PropertiesContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_properties(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_properties(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for PropertiesContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_properties(self);
	}
}

impl<'input> CustomRuleContext<'input> for PropertiesContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_properties }
	//fn type_rule_index() -> usize where Self: Sized { RULE_properties }
}
antlr_rust::tid!{PropertiesContextExt<'a>}

impl<'input> PropertiesContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<PropertiesContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PropertiesContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait PropertiesContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<PropertiesContextExt<'input>>{

fn property_all(&self) ->  Vec<Rc<PropertyContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn property(&self, i: usize) -> Option<Rc<PropertyContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}

}

impl<'input> PropertiesContextAttrs<'input> for PropertiesContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn properties(&mut self,)
	-> Result<Rc<PropertiesContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PropertiesContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 34, RULE_properties);
        let mut _localctx: Rc<PropertiesContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			let mut _alt: isize;
			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			/*InvokeRule property*/
			recog.base.set_state(331);
			recog.property()?;

			recog.base.set_state(342);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(63,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					{
					{
					recog.base.set_state(333);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(332);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					recog.base.set_state(335);
					recog.base.match_token(T__3,&mut recog.err_handler)?;

					recog.base.set_state(337);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==SP {
						{
						recog.base.set_state(336);
						recog.base.match_token(SP,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule property*/
					recog.base.set_state(339);
					recog.property()?;

					}
					} 
				}
				recog.base.set_state(344);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(63,&mut recog.base)?;
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- property ----------------
pub type PropertyContextAll<'input> = PropertyContext<'input>;


pub type PropertyContext<'input> = BaseParserRuleContext<'input,PropertyContextExt<'input>>;

#[derive(Clone)]
pub struct PropertyContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for PropertyContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for PropertyContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_property(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_property(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for PropertyContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_property(self);
	}
}

impl<'input> CustomRuleContext<'input> for PropertyContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_property }
	//fn type_rule_index() -> usize where Self: Sized { RULE_property }
}
antlr_rust::tid!{PropertyContextExt<'a>}

impl<'input> PropertyContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<PropertyContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PropertyContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait PropertyContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<PropertyContextExt<'input>>{

fn key(&self) -> Option<Rc<KeyContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves all `TerminalNode`s corresponding to token SP in current rule
fn SP_all(&self) -> Vec<Rc<TerminalNode<'input,pgsParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token SP, starting from 0.
/// Returns `None` if number of children corresponding to token SP is less or equal than `i`.
fn SP(&self, i: usize) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(SP, i)
}
fn propertyType(&self) -> Option<Rc<PropertyTypeContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token OPTIONAL
/// Returns `None` if there is no child corresponding to token OPTIONAL
fn OPTIONAL(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(OPTIONAL, 0)
}

}

impl<'input> PropertyContextAttrs<'input> for PropertyContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn property(&mut self,)
	-> Result<Rc<PropertyContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PropertyContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 36, RULE_property);
        let mut _localctx: Rc<PropertyContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(347);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==OPTIONAL {
				{
				recog.base.set_state(345);
				recog.base.match_token(OPTIONAL,&mut recog.err_handler)?;

				recog.base.set_state(346);
				recog.base.match_token(SP,&mut recog.err_handler)?;

				}
			}

			/*InvokeRule key*/
			recog.base.set_state(349);
			recog.key()?;

			recog.base.set_state(350);
			recog.base.match_token(SP,&mut recog.err_handler)?;

			/*InvokeRule propertyType*/
			recog.base.set_state(351);
			recog.propertyType()?;

			recog.base.set_state(353);
			recog.err_handler.sync(&mut recog.base)?;
			match  recog.interpreter.adaptive_predict(65,&mut recog.base)? {
				x if x == 1=>{
					{
					recog.base.set_state(352);
					recog.base.match_token(SP,&mut recog.err_handler)?;

					}
				}

				_ => {}
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- propertyType ----------------
pub type PropertyTypeContextAll<'input> = PropertyTypeContext<'input>;


pub type PropertyTypeContext<'input> = BaseParserRuleContext<'input,PropertyTypeContextExt<'input>>;

#[derive(Clone)]
pub struct PropertyTypeContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for PropertyTypeContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for PropertyTypeContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_propertyType(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_propertyType(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for PropertyTypeContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_propertyType(self);
	}
}

impl<'input> CustomRuleContext<'input> for PropertyTypeContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_propertyType }
	//fn type_rule_index() -> usize where Self: Sized { RULE_propertyType }
}
antlr_rust::tid!{PropertyTypeContextExt<'a>}

impl<'input> PropertyTypeContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<PropertyTypeContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PropertyTypeContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait PropertyTypeContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<PropertyTypeContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token StringLiteral
/// Returns `None` if there is no child corresponding to token StringLiteral
fn StringLiteral(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(StringLiteral, 0)
}

}

impl<'input> PropertyTypeContextAttrs<'input> for PropertyTypeContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn propertyType(&mut self,)
	-> Result<Rc<PropertyTypeContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PropertyTypeContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 38, RULE_propertyType);
        let mut _localctx: Rc<PropertyTypeContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(355);
			recog.base.match_token(StringLiteral,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- key ----------------
pub type KeyContextAll<'input> = KeyContext<'input>;


pub type KeyContext<'input> = BaseParserRuleContext<'input,KeyContextExt<'input>>;

#[derive(Clone)]
pub struct KeyContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for KeyContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for KeyContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_key(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_key(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for KeyContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_key(self);
	}
}

impl<'input> CustomRuleContext<'input> for KeyContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_key }
	//fn type_rule_index() -> usize where Self: Sized { RULE_key }
}
antlr_rust::tid!{KeyContextExt<'a>}

impl<'input> KeyContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<KeyContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,KeyContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait KeyContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<KeyContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token StringLiteral
/// Returns `None` if there is no child corresponding to token StringLiteral
fn StringLiteral(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(StringLiteral, 0)
}

}

impl<'input> KeyContextAttrs<'input> for KeyContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn key(&mut self,)
	-> Result<Rc<KeyContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = KeyContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 40, RULE_key);
        let mut _localctx: Rc<KeyContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(357);
			recog.base.match_token(StringLiteral,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- labelName ----------------
pub type LabelNameContextAll<'input> = LabelNameContext<'input>;


pub type LabelNameContext<'input> = BaseParserRuleContext<'input,LabelNameContextExt<'input>>;

#[derive(Clone)]
pub struct LabelNameContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for LabelNameContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for LabelNameContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_labelName(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_labelName(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for LabelNameContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_labelName(self);
	}
}

impl<'input> CustomRuleContext<'input> for LabelNameContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_labelName }
	//fn type_rule_index() -> usize where Self: Sized { RULE_labelName }
}
antlr_rust::tid!{LabelNameContextExt<'a>}

impl<'input> LabelNameContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<LabelNameContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,LabelNameContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait LabelNameContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<LabelNameContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token StringLiteral
/// Returns `None` if there is no child corresponding to token StringLiteral
fn StringLiteral(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(StringLiteral, 0)
}

}

impl<'input> LabelNameContextAttrs<'input> for LabelNameContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn labelName(&mut self,)
	-> Result<Rc<LabelNameContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = LabelNameContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 42, RULE_labelName);
        let mut _localctx: Rc<LabelNameContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(359);
			recog.base.match_token(StringLiteral,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- typeName ----------------
pub type TypeNameContextAll<'input> = TypeNameContext<'input>;


pub type TypeNameContext<'input> = BaseParserRuleContext<'input,TypeNameContextExt<'input>>;

#[derive(Clone)]
pub struct TypeNameContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for TypeNameContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for TypeNameContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_typeName(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_typeName(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for TypeNameContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_typeName(self);
	}
}

impl<'input> CustomRuleContext<'input> for TypeNameContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_typeName }
	//fn type_rule_index() -> usize where Self: Sized { RULE_typeName }
}
antlr_rust::tid!{TypeNameContextExt<'a>}

impl<'input> TypeNameContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<TypeNameContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,TypeNameContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait TypeNameContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<TypeNameContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token StringLiteral
/// Returns `None` if there is no child corresponding to token StringLiteral
fn StringLiteral(&self) -> Option<Rc<TerminalNode<'input,pgsParserContextType>>> where Self:Sized{
	self.get_token(StringLiteral, 0)
}

}

impl<'input> TypeNameContextAttrs<'input> for TypeNameContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn typeName(&mut self,)
	-> Result<Rc<TypeNameContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = TypeNameContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 44, RULE_typeName);
        let mut _localctx: Rc<TypeNameContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(361);
			recog.base.match_token(StringLiteral,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- dash ----------------
pub type DashContextAll<'input> = DashContext<'input>;


pub type DashContext<'input> = BaseParserRuleContext<'input,DashContextExt<'input>>;

#[derive(Clone)]
pub struct DashContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for DashContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for DashContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_dash(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_dash(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for DashContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_dash(self);
	}
}

impl<'input> CustomRuleContext<'input> for DashContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_dash }
	//fn type_rule_index() -> usize where Self: Sized { RULE_dash }
}
antlr_rust::tid!{DashContextExt<'a>}

impl<'input> DashContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<DashContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,DashContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait DashContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<DashContextExt<'input>>{


}

impl<'input> DashContextAttrs<'input> for DashContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn dash(&mut self,)
	-> Result<Rc<DashContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = DashContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 46, RULE_dash);
        let mut _localctx: Rc<DashContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(363);
			_la = recog.base.input.la(1);
			if { !((((_la) & !0x3f) == 0 && ((1usize << _la) & ((1usize << T__9) | (1usize << T__10) | (1usize << T__11) | (1usize << T__12) | (1usize << T__13) | (1usize << T__14) | (1usize << T__15) | (1usize << T__16) | (1usize << T__17) | (1usize << T__18) | (1usize << T__19) | (1usize << T__20))) != 0)) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}
//------------------- rightArrowHead ----------------
pub type RightArrowHeadContextAll<'input> = RightArrowHeadContext<'input>;


pub type RightArrowHeadContext<'input> = BaseParserRuleContext<'input,RightArrowHeadContextExt<'input>>;

#[derive(Clone)]
pub struct RightArrowHeadContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> pgsParserContext<'input> for RightArrowHeadContext<'input>{}

impl<'input,'a> Listenable<dyn pgsListener<'input> + 'a> for RightArrowHeadContext<'input>{
		fn enter(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.enter_every_rule(self);
			listener.enter_rightArrowHead(self);
		}
		fn exit(&self,listener: &mut (dyn pgsListener<'input> + 'a)) {
			listener.exit_rightArrowHead(self);
			listener.exit_every_rule(self);
		}
}

impl<'input,'a> Visitable<dyn pgsVisitor<'input> + 'a> for RightArrowHeadContext<'input>{
	fn accept(&self,visitor: &mut (dyn pgsVisitor<'input> + 'a)) {
		visitor.visit_rightArrowHead(self);
	}
}

impl<'input> CustomRuleContext<'input> for RightArrowHeadContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = pgsParserContextType;
	fn get_rule_index(&self) -> usize { RULE_rightArrowHead }
	//fn type_rule_index() -> usize where Self: Sized { RULE_rightArrowHead }
}
antlr_rust::tid!{RightArrowHeadContextExt<'a>}

impl<'input> RightArrowHeadContextExt<'input>{
	fn new(parent: Option<Rc<dyn pgsParserContext<'input> + 'input > >, invoking_state: isize) -> Rc<RightArrowHeadContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,RightArrowHeadContextExt{
				ph:PhantomData
			}),
		)
	}
}

pub trait RightArrowHeadContextAttrs<'input>: pgsParserContext<'input> + BorrowMut<RightArrowHeadContextExt<'input>>{


}

impl<'input> RightArrowHeadContextAttrs<'input> for RightArrowHeadContext<'input>{}

impl<'input, I, H> pgsParser<'input, I, H>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
    H: ErrorStrategy<'input,BaseParserType<'input,I>>
{
	pub fn rightArrowHead(&mut self,)
	-> Result<Rc<RightArrowHeadContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = RightArrowHeadContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 48, RULE_rightArrowHead);
        let mut _localctx: Rc<RightArrowHeadContextAll> = _localctx;
		let mut _la: isize = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1);
			recog.base.enter_outer_alt(None, 1);
			{
			recog.base.set_state(365);
			_la = recog.base.input.la(1);
			if { !((((_la) & !0x3f) == 0 && ((1usize << _la) & ((1usize << T__21) | (1usize << T__22) | (1usize << T__23) | (1usize << T__24) | (1usize << T__25))) != 0)) } {
				recog.err_handler.recover_inline(&mut recog.base)?;

			}
			else {
				if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
				recog.err_handler.report_match(&mut recog.base);
				recog.base.consume(&mut recog.err_handler);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule();

		Ok(_localctx)
	}
}

lazy_static! {
    static ref _ATN: Arc<ATN> =
        Arc::new(ATNDeserializer::new(None).deserialize(_serializedATN.chars()));
    static ref _decision_to_DFA: Arc<Vec<antlr_rust::RwLock<DFA>>> = {
        let mut dfa = Vec::new();
        let size = _ATN.decision_to_state.len();
        for i in 0..size {
            dfa.push(DFA::new(
                _ATN.clone(),
                _ATN.get_decision_state(i),
                i as isize,
            ).into())
        }
        Arc::new(dfa)
    };
}



const _serializedATN:&'static str =
	"\x03\u{608b}\u{a72a}\u{8133}\u{b9ed}\u{417c}\u{3be7}\u{7786}\u{5964}\x03\
	\x34\u{172}\x04\x02\x09\x02\x04\x03\x09\x03\x04\x04\x09\x04\x04\x05\x09\
	\x05\x04\x06\x09\x06\x04\x07\x09\x07\x04\x08\x09\x08\x04\x09\x09\x09\x04\
	\x0a\x09\x0a\x04\x0b\x09\x0b\x04\x0c\x09\x0c\x04\x0d\x09\x0d\x04\x0e\x09\
	\x0e\x04\x0f\x09\x0f\x04\x10\x09\x10\x04\x11\x09\x11\x04\x12\x09\x12\x04\
	\x13\x09\x13\x04\x14\x09\x14\x04\x15\x09\x15\x04\x16\x09\x16\x04\x17\x09\
	\x17\x04\x18\x09\x18\x04\x19\x09\x19\x04\x1a\x09\x1a\x03\x02\x05\x02\x36\
	\x0a\x02\x03\x02\x03\x02\x05\x02\x3a\x0a\x02\x03\x02\x05\x02\x3d\x0a\x02\
	\x03\x02\x05\x02\x40\x0a\x02\x03\x02\x07\x02\x43\x0a\x02\x0c\x02\x0e\x02\
	\x46\x0b\x02\x03\x02\x05\x02\x49\x0a\x02\x03\x02\x03\x02\x05\x02\x4d\x0a\
	\x02\x05\x02\x4f\x0a\x02\x03\x02\x05\x02\x52\x0a\x02\x03\x02\x03\x02\x03\
	\x03\x03\x03\x03\x03\x05\x03\x59\x0a\x03\x03\x04\x03\x04\x03\x04\x03\x04\
	\x03\x04\x03\x04\x03\x04\x03\x04\x05\x04\x63\x0a\x04\x03\x04\x03\x04\x03\
	\x05\x03\x05\x03\x05\x03\x05\x03\x05\x03\x05\x03\x05\x03\x05\x05\x05\x6f\
	\x0a\x05\x03\x05\x03\x05\x03\x06\x03\x06\x03\x06\x03\x06\x03\x06\x03\x06\
	\x03\x06\x03\x06\x03\x07\x03\x07\x03\x07\x03\x07\x05\x07\x7f\x0a\x07\x03\
	\x07\x03\x07\x03\x08\x03\x08\x03\x09\x03\x09\x03\x09\x05\x09\u{88}\x0a\x09\
	\x03\x09\x05\x09\u{8b}\x0a\x09\x03\x09\x03\x09\x05\x09\u{8f}\x0a\x09\x03\
	\x09\x05\x09\u{92}\x0a\x09\x03\x09\x05\x09\u{95}\x0a\x09\x03\x09\x03\x09\
	\x03\x0a\x03\x0a\x05\x0a\u{9b}\x0a\x0a\x03\x0a\x03\x0a\x05\x0a\u{9f}\x0a\
	\x0a\x03\x0a\x07\x0a\u{a2}\x0a\x0a\x0c\x0a\x0e\x0a\u{a5}\x0b\x0a\x03\x0b\
	\x03\x0b\x03\x0b\x05\x0b\u{aa}\x0a\x0b\x03\x0c\x03\x0c\x05\x0c\u{ae}\x0a\
	\x0c\x03\x0c\x03\x0c\x05\x0c\u{b2}\x0a\x0c\x03\x0c\x03\x0c\x05\x0c\u{b6}\
	\x0a\x0c\x03\x0c\x03\x0c\x03\x0d\x03\x0d\x05\x0d\u{bc}\x0a\x0d\x03\x0d\x03\
	\x0d\x05\x0d\u{c0}\x0a\x0d\x03\x0d\x03\x0d\x05\x0d\u{c4}\x0a\x0d\x03\x0d\
	\x03\x0d\x03\x0d\x05\x0d\u{c9}\x0a\x0d\x03\x0d\x03\x0d\x03\x0e\x03\x0e\x05\
	\x0e\u{cf}\x0a\x0e\x03\x0e\x03\x0e\x05\x0e\u{d3}\x0a\x0e\x03\x0e\x03\x0e\
	\x05\x0e\u{d7}\x0a\x0e\x03\x0e\x03\x0e\x03\x0f\x03\x0f\x05\x0f\u{dd}\x0a\
	\x0f\x03\x0f\x03\x0f\x05\x0f\u{e1}\x0a\x0f\x03\x0f\x03\x0f\x03\x10\x03\x10\
	\x05\x10\u{e7}\x0a\x10\x03\x10\x05\x10\u{ea}\x0a\x10\x03\x10\x05\x10\u{ed}\
	\x0a\x10\x03\x10\x05\x10\u{f0}\x0a\x10\x03\x10\x05\x10\u{f3}\x0a\x10\x03\
	\x10\x05\x10\u{f6}\x0a\x10\x03\x11\x03\x11\x03\x11\x05\x11\u{fb}\x0a\x11\
	\x03\x11\x03\x11\x05\x11\u{ff}\x0a\x11\x03\x11\x03\x11\x03\x11\x03\x11\x05\
	\x11\u{105}\x0a\x11\x03\x11\x03\x11\x05\x11\u{109}\x0a\x11\x03\x11\x03\x11\
	\x03\x11\x03\x11\x05\x11\u{10f}\x0a\x11\x03\x11\x03\x11\x05\x11\u{113}\x0a\
	\x11\x03\x11\x03\x11\x05\x11\u{117}\x0a\x11\x03\x11\x03\x11\x03\x11\x05\
	\x11\u{11c}\x0a\x11\x03\x11\x03\x11\x05\x11\u{120}\x0a\x11\x03\x11\x03\x11\
	\x03\x11\x05\x11\u{125}\x0a\x11\x03\x11\x07\x11\u{128}\x0a\x11\x0c\x11\x0e\
	\x11\u{12b}\x0b\x11\x03\x12\x03\x12\x05\x12\u{12f}\x0a\x12\x03\x12\x03\x12\
	\x05\x12\u{133}\x0a\x12\x03\x12\x03\x12\x05\x12\u{137}\x0a\x12\x03\x12\x05\
	\x12\u{13a}\x0a\x12\x03\x12\x05\x12\u{13d}\x0a\x12\x03\x12\x03\x12\x03\x12\
	\x03\x12\x05\x12\u{143}\x0a\x12\x03\x12\x05\x12\u{146}\x0a\x12\x03\x12\x05\
	\x12\u{149}\x0a\x12\x03\x12\x05\x12\u{14c}\x0a\x12\x03\x13\x03\x13\x05\x13\
	\u{150}\x0a\x13\x03\x13\x03\x13\x05\x13\u{154}\x0a\x13\x03\x13\x07\x13\u{157}\
	\x0a\x13\x0c\x13\x0e\x13\u{15a}\x0b\x13\x03\x14\x03\x14\x05\x14\u{15e}\x0a\
	\x14\x03\x14\x03\x14\x03\x14\x03\x14\x05\x14\u{164}\x0a\x14\x03\x15\x03\
	\x15\x03\x16\x03\x16\x03\x17\x03\x17\x03\x18\x03\x18\x03\x19\x03\x19\x03\
	\x1a\x03\x1a\x03\x1a\x02\x03\x20\x1b\x02\x04\x06\x08\x0a\x0c\x0e\x10\x12\
	\x14\x16\x18\x1a\x1c\x1e\x20\x22\x24\x26\x28\x2a\x2c\x2e\x30\x32\x02\x05\
	\x03\x02\x24\x25\x03\x02\x0c\x17\x03\x02\x18\x1c\x02\u{19f}\x02\x35\x03\
	\x02\x02\x02\x04\x58\x03\x02\x02\x02\x06\x5a\x03\x02\x02\x02\x08\x66\x03\
	\x02\x02\x02\x0a\x72\x03\x02\x02\x02\x0c\x7a\x03\x02\x02\x02\x0e\u{82}\x03\
	\x02\x02\x02\x10\u{87}\x03\x02\x02\x02\x12\u{98}\x03\x02\x02\x02\x14\u{a9}\
	\x03\x02\x02\x02\x16\u{ab}\x03\x02\x02\x02\x18\u{b9}\x03\x02\x02\x02\x1a\
	\u{cc}\x03\x02\x02\x02\x1c\u{da}\x03\x02\x02\x02\x1e\u{e9}\x03\x02\x02\x02\
	\x20\u{10e}\x03\x02\x02\x02\x22\u{14b}\x03\x02\x02\x02\x24\u{14d}\x03\x02\
	\x02\x02\x26\u{15d}\x03\x02\x02\x02\x28\u{165}\x03\x02\x02\x02\x2a\u{167}\
	\x03\x02\x02\x02\x2c\u{169}\x03\x02\x02\x02\x2e\u{16b}\x03\x02\x02\x02\x30\
	\u{16d}\x03\x02\x02\x02\x32\u{16f}\x03\x02\x02\x02\x34\x36\x07\x28\x02\x02\
	\x35\x34\x03\x02\x02\x02\x35\x36\x03\x02\x02\x02\x36\x37\x03\x02\x02\x02\
	\x37\x44\x05\x04\x03\x02\x38\x3a\x07\x28\x02\x02\x39\x38\x03\x02\x02\x02\
	\x39\x3a\x03\x02\x02\x02\x3a\x3c\x03\x02\x02\x02\x3b\x3d\x07\x03\x02\x02\
	\x3c\x3b\x03\x02\x02\x02\x3c\x3d\x03\x02\x02\x02\x3d\x3f\x03\x02\x02\x02\
	\x3e\x40\x07\x28\x02\x02\x3f\x3e\x03\x02\x02\x02\x3f\x40\x03\x02\x02\x02\
	\x40\x41\x03\x02\x02\x02\x41\x43\x05\x04\x03\x02\x42\x39\x03\x02\x02\x02\
	\x43\x46\x03\x02\x02\x02\x44\x42\x03\x02\x02\x02\x44\x45\x03\x02\x02\x02\
	\x45\x4e\x03\x02\x02\x02\x46\x44\x03\x02\x02\x02\x47\x49\x07\x28\x02\x02\
	\x48\x47\x03\x02\x02\x02\x48\x49\x03\x02\x02\x02\x49\x4a\x03\x02\x02\x02\
	\x4a\x4c\x07\x03\x02\x02\x4b\x4d\x07\x28\x02\x02\x4c\x4b\x03\x02\x02\x02\
	\x4c\x4d\x03\x02\x02\x02\x4d\x4f\x03\x02\x02\x02\x4e\x48\x03\x02\x02\x02\
	\x4e\x4f\x03\x02\x02\x02\x4f\x51\x03\x02\x02\x02\x50\x52\x07\x28\x02\x02\
	\x51\x50\x03\x02\x02\x02\x51\x52\x03\x02\x02\x02\x52\x53\x03\x02\x02\x02\
	\x53\x54\x07\x02\x02\x03\x54\x03\x03\x02\x02\x02\x55\x59\x05\x06\x04\x02\
	\x56\x59\x05\x08\x05\x02\x57\x59\x05\x0a\x06\x02\x58\x55\x03\x02\x02\x02\
	\x58\x56\x03\x02\x02\x02\x58\x57\x03\x02\x02\x02\x59\x05\x03\x02\x02\x02\
	\x5a\x5b\x07\x1d\x02\x02\x5b\x5c\x07\x28\x02\x02\x5c\x5d\x07\x1e\x02\x02\
	\x5d\x5e\x07\x28\x02\x02\x5e\x5f\x07\x22\x02\x02\x5f\x62\x07\x28\x02\x02\
	\x60\x61\x07\x26\x02\x02\x61\x63\x07\x28\x02\x02\x62\x60\x03\x02\x02\x02\
	\x62\x63\x03\x02\x02\x02\x63\x64\x03\x02\x02\x02\x64\x65\x05\x16\x0c\x02\
	\x65\x07\x03\x02\x02\x02\x66\x67\x07\x1d\x02\x02\x67\x68\x07\x28\x02\x02\
	\x68\x69\x07\x1f\x02\x02\x69\x6a\x07\x28\x02\x02\x6a\x6b\x07\x22\x02\x02\
	\x6b\x6e\x07\x28\x02\x02\x6c\x6d\x07\x26\x02\x02\x6d\x6f\x07\x28\x02\x02\
	\x6e\x6c\x03\x02\x02\x02\x6e\x6f\x03\x02\x02\x02\x6f\x70\x03\x02\x02\x02\
	\x70\x71\x05\x18\x0d\x02\x71\x09\x03\x02\x02\x02\x72\x73\x07\x1d\x02\x02\
	\x73\x74\x07\x28\x02\x02\x74\x75\x07\x23\x02\x02\x75\x76\x07\x28\x02\x02\
	\x76\x77\x07\x22\x02\x02\x77\x78\x07\x28\x02\x02\x78\x79\x05\x0c\x07\x02\
	\x79\x0b\x03\x02\x02\x02\x7a\x7b\x05\x2e\x18\x02\x7b\x7c\x07\x28\x02\x02\
	\x7c\x7e\x05\x0e\x08\x02\x7d\x7f\x07\x28\x02\x02\x7e\x7d\x03\x02\x02\x02\
	\x7e\x7f\x03\x02\x02\x02\x7f\u{80}\x03\x02\x02\x02\u{80}\u{81}\x05\x10\x09\
	\x02\u{81}\x0d\x03\x02\x02\x02\u{82}\u{83}\x09\x02\x02\x02\u{83}\x0f\x03\
	\x02\x02\x02\u{84}\u{85}\x07\x27\x02\x02\u{85}\u{86}\x07\x28\x02\x02\u{86}\
	\u{88}\x05\x2e\x18\x02\u{87}\u{84}\x03\x02\x02\x02\u{87}\u{88}\x03\x02\x02\
	\x02\u{88}\u{8a}\x03\x02\x02\x02\u{89}\u{8b}\x07\x28\x02\x02\u{8a}\u{89}\
	\x03\x02\x02\x02\u{8a}\u{8b}\x03\x02\x02\x02\u{8b}\u{8c}\x03\x02\x02\x02\
	\u{8c}\u{8e}\x07\x04\x02\x02\u{8d}\u{8f}\x07\x28\x02\x02\u{8e}\u{8d}\x03\
	\x02\x02\x02\u{8e}\u{8f}\x03\x02\x02\x02\u{8f}\u{91}\x03\x02\x02\x02\u{90}\
	\u{92}\x05\x12\x0a\x02\u{91}\u{90}\x03\x02\x02\x02\u{91}\u{92}\x03\x02\x02\
	\x02\u{92}\u{94}\x03\x02\x02\x02\u{93}\u{95}\x07\x28\x02\x02\u{94}\u{93}\
	\x03\x02\x02\x02\u{94}\u{95}\x03\x02\x02\x02\u{95}\u{96}\x03\x02\x02\x02\
	\u{96}\u{97}\x07\x05\x02\x02\u{97}\x11\x03\x02\x02\x02\u{98}\u{a3}\x05\x14\
	\x0b\x02\u{99}\u{9b}\x07\x28\x02\x02\u{9a}\u{99}\x03\x02\x02\x02\u{9a}\u{9b}\
	\x03\x02\x02\x02\u{9b}\u{9c}\x03\x02\x02\x02\u{9c}\u{9e}\x07\x06\x02\x02\
	\u{9d}\u{9f}\x07\x28\x02\x02\u{9e}\u{9d}\x03\x02\x02\x02\u{9e}\u{9f}\x03\
	\x02\x02\x02\u{9f}\u{a0}\x03\x02\x02\x02\u{a0}\u{a2}\x05\x14\x0b\x02\u{a1}\
	\u{9a}\x03\x02\x02\x02\u{a2}\u{a5}\x03\x02\x02\x02\u{a3}\u{a1}\x03\x02\x02\
	\x02\u{a3}\u{a4}\x03\x02\x02\x02\u{a4}\x13\x03\x02\x02\x02\u{a5}\u{a3}\x03\
	\x02\x02\x02\u{a6}\u{aa}\x05\x2e\x18\x02\u{a7}\u{aa}\x05\x16\x0c\x02\u{a8}\
	\u{aa}\x05\x18\x0d\x02\u{a9}\u{a6}\x03\x02\x02\x02\u{a9}\u{a7}\x03\x02\x02\
	\x02\u{a9}\u{a8}\x03\x02\x02\x02\u{aa}\x15\x03\x02\x02\x02\u{ab}\u{ad}\x07\
	\x07\x02\x02\u{ac}\u{ae}\x07\x28\x02\x02\u{ad}\u{ac}\x03\x02\x02\x02\u{ad}\
	\u{ae}\x03\x02\x02\x02\u{ae}\u{af}\x03\x02\x02\x02\u{af}\u{b1}\x05\x2e\x18\
	\x02\u{b0}\u{b2}\x07\x28\x02\x02\u{b1}\u{b0}\x03\x02\x02\x02\u{b1}\u{b2}\
	\x03\x02\x02\x02\u{b2}\u{b3}\x03\x02\x02\x02\u{b3}\u{b5}\x05\x1e\x10\x02\
	\u{b4}\u{b6}\x07\x28\x02\x02\u{b5}\u{b4}\x03\x02\x02\x02\u{b5}\u{b6}\x03\
	\x02\x02\x02\u{b6}\u{b7}\x03\x02\x02\x02\u{b7}\u{b8}\x07\x08\x02\x02\u{b8}\
	\x17\x03\x02\x02\x02\u{b9}\u{bb}\x05\x1c\x0f\x02\u{ba}\u{bc}\x07\x28\x02\
	\x02\u{bb}\u{ba}\x03\x02\x02\x02\u{bb}\u{bc}\x03\x02\x02\x02\u{bc}\u{bd}\
	\x03\x02\x02\x02\u{bd}\u{bf}\x05\x30\x19\x02\u{be}\u{c0}\x07\x28\x02\x02\
	\u{bf}\u{be}\x03\x02\x02\x02\u{bf}\u{c0}\x03\x02\x02\x02\u{c0}\u{c1}\x03\
	\x02\x02\x02\u{c1}\u{c3}\x05\x1a\x0e\x02\u{c2}\u{c4}\x07\x28\x02\x02\u{c3}\
	\u{c2}\x03\x02\x02\x02\u{c3}\u{c4}\x03\x02\x02\x02\u{c4}\u{c5}\x03\x02\x02\
	\x02\u{c5}\u{c6}\x05\x30\x19\x02\u{c6}\u{c8}\x05\x32\x1a\x02\u{c7}\u{c9}\
	\x07\x28\x02\x02\u{c8}\u{c7}\x03\x02\x02\x02\u{c8}\u{c9}\x03\x02\x02\x02\
	\u{c9}\u{ca}\x03\x02\x02\x02\u{ca}\u{cb}\x05\x1c\x0f\x02\u{cb}\x19\x03\x02\
	\x02\x02\u{cc}\u{ce}\x07\x09\x02\x02\u{cd}\u{cf}\x07\x28\x02\x02\u{ce}\u{cd}\
	\x03\x02\x02\x02\u{ce}\u{cf}\x03\x02\x02\x02\u{cf}\u{d0}\x03\x02\x02\x02\
	\u{d0}\u{d2}\x05\x2e\x18\x02\u{d1}\u{d3}\x07\x28\x02\x02\u{d2}\u{d1}\x03\
	\x02\x02\x02\u{d2}\u{d3}\x03\x02\x02\x02\u{d3}\u{d4}\x03\x02\x02\x02\u{d4}\
	\u{d6}\x05\x1e\x10\x02\u{d5}\u{d7}\x07\x28\x02\x02\u{d6}\u{d5}\x03\x02\x02\
	\x02\u{d6}\u{d7}\x03\x02\x02\x02\u{d7}\u{d8}\x03\x02\x02\x02\u{d8}\u{d9}\
	\x07\x0a\x02\x02\u{d9}\x1b\x03\x02\x02\x02\u{da}\u{dc}\x07\x07\x02\x02\u{db}\
	\u{dd}\x07\x28\x02\x02\u{dc}\u{db}\x03\x02\x02\x02\u{dc}\u{dd}\x03\x02\x02\
	\x02\u{dd}\u{de}\x03\x02\x02\x02\u{de}\u{e0}\x05\x1e\x10\x02\u{df}\u{e1}\
	\x07\x28\x02\x02\u{e0}\u{df}\x03\x02\x02\x02\u{e0}\u{e1}\x03\x02\x02\x02\
	\u{e1}\u{e2}\x03\x02\x02\x02\u{e2}\u{e3}\x07\x08\x02\x02\u{e3}\x1d\x03\x02\
	\x02\x02\u{e4}\u{e6}\x07\x0b\x02\x02\u{e5}\u{e7}\x07\x28\x02\x02\u{e6}\u{e5}\
	\x03\x02\x02\x02\u{e6}\u{e7}\x03\x02\x02\x02\u{e7}\u{e8}\x03\x02\x02\x02\
	\u{e8}\u{ea}\x05\x20\x11\x02\u{e9}\u{e4}\x03\x02\x02\x02\u{e9}\u{ea}\x03\
	\x02\x02\x02\u{ea}\u{ec}\x03\x02\x02\x02\u{eb}\u{ed}\x07\x28\x02\x02\u{ec}\
	\u{eb}\x03\x02\x02\x02\u{ec}\u{ed}\x03\x02\x02\x02\u{ed}\u{ef}\x03\x02\x02\
	\x02\u{ee}\u{f0}\x07\x20\x02\x02\u{ef}\u{ee}\x03\x02\x02\x02\u{ef}\u{f0}\
	\x03\x02\x02\x02\u{f0}\u{f2}\x03\x02\x02\x02\u{f1}\u{f3}\x07\x28\x02\x02\
	\u{f2}\u{f1}\x03\x02\x02\x02\u{f2}\u{f3}\x03\x02\x02\x02\u{f3}\u{f5}\x03\
	\x02\x02\x02\u{f4}\u{f6}\x05\x22\x12\x02\u{f5}\u{f4}\x03\x02\x02\x02\u{f5}\
	\u{f6}\x03\x02\x02\x02\u{f6}\x1f\x03\x02\x02\x02\u{f7}\u{f8}\x08\x11\x01\
	\x02\u{f8}\u{fa}\x07\x07\x02\x02\u{f9}\u{fb}\x07\x28\x02\x02\u{fa}\u{f9}\
	\x03\x02\x02\x02\u{fa}\u{fb}\x03\x02\x02\x02\u{fb}\u{fc}\x03\x02\x02\x02\
	\u{fc}\u{fe}\x05\x20\x11\x02\u{fd}\u{ff}\x07\x28\x02\x02\u{fe}\u{fd}\x03\
	\x02\x02\x02\u{fe}\u{ff}\x03\x02\x02\x02\u{ff}\u{100}\x03\x02\x02\x02\u{100}\
	\u{101}\x07\x08\x02\x02\u{101}\u{10f}\x03\x02\x02\x02\u{102}\u{104}\x07\
	\x09\x02\x02\u{103}\u{105}\x07\x28\x02\x02\u{104}\u{103}\x03\x02\x02\x02\
	\u{104}\u{105}\x03\x02\x02\x02\u{105}\u{106}\x03\x02\x02\x02\u{106}\u{108}\
	\x05\x20\x11\x02\u{107}\u{109}\x07\x28\x02\x02\u{108}\u{107}\x03\x02\x02\
	\x02\u{108}\u{109}\x03\x02\x02\x02\u{109}\u{10a}\x03\x02\x02\x02\u{10a}\
	\u{10b}\x07\x0a\x02\x02\u{10b}\u{10f}\x03\x02\x02\x02\u{10c}\u{10f}\x05\
	\x2c\x17\x02\u{10d}\u{10f}\x05\x2e\x18\x02\u{10e}\u{f7}\x03\x02\x02\x02\
	\u{10e}\u{102}\x03\x02\x02\x02\u{10e}\u{10c}\x03\x02\x02\x02\u{10e}\u{10d}\
	\x03\x02\x02\x02\u{10f}\u{129}\x03\x02\x02\x02\u{110}\u{112}\x0c\x06\x02\
	\x02\u{111}\u{113}\x07\x28\x02\x02\u{112}\u{111}\x03\x02\x02\x02\u{112}\
	\u{113}\x03\x02\x02\x02\u{113}\u{114}\x03\x02\x02\x02\u{114}\u{116}\x07\
	\x29\x02\x02\u{115}\u{117}\x07\x28\x02\x02\u{116}\u{115}\x03\x02\x02\x02\
	\u{116}\u{117}\x03\x02\x02\x02\u{117}\u{118}\x03\x02\x02\x02\u{118}\u{128}\
	\x05\x20\x11\x07\u{119}\u{11b}\x0c\x05\x02\x02\u{11a}\u{11c}\x07\x28\x02\
	\x02\u{11b}\u{11a}\x03\x02\x02\x02\u{11b}\u{11c}\x03\x02\x02\x02\u{11c}\
	\u{11d}\x03\x02\x02\x02\u{11d}\u{11f}\x07\x2a\x02\x02\u{11e}\u{120}\x07\
	\x28\x02\x02\u{11f}\u{11e}\x03\x02\x02\x02\u{11f}\u{120}\x03\x02\x02\x02\
	\u{120}\u{121}\x03\x02\x02\x02\u{121}\u{128}\x05\x20\x11\x06\u{122}\u{124}\
	\x0c\x07\x02\x02\u{123}\u{125}\x07\x28\x02\x02\u{124}\u{123}\x03\x02\x02\
	\x02\u{124}\u{125}\x03\x02\x02\x02\u{125}\u{126}\x03\x02\x02\x02\u{126}\
	\u{128}\x07\x2b\x02\x02\u{127}\u{110}\x03\x02\x02\x02\u{127}\u{119}\x03\
	\x02\x02\x02\u{127}\u{122}\x03\x02\x02\x02\u{128}\u{12b}\x03\x02\x02\x02\
	\u{129}\u{127}\x03\x02\x02\x02\u{129}\u{12a}\x03\x02\x02\x02\u{12a}\x21\
	\x03\x02\x02\x02\u{12b}\u{129}\x03\x02\x02\x02\u{12c}\u{12e}\x07\x04\x02\
	\x02\u{12d}\u{12f}\x07\x28\x02\x02\u{12e}\u{12d}\x03\x02\x02\x02\u{12e}\
	\u{12f}\x03\x02\x02\x02\u{12f}\u{130}\x03\x02\x02\x02\u{130}\u{139}\x05\
	\x24\x13\x02\u{131}\u{133}\x07\x28\x02\x02\u{132}\u{131}\x03\x02\x02\x02\
	\u{132}\u{133}\x03\x02\x02\x02\u{133}\u{134}\x03\x02\x02\x02\u{134}\u{136}\
	\x07\x06\x02\x02\u{135}\u{137}\x07\x28\x02\x02\u{136}\u{135}\x03\x02\x02\
	\x02\u{136}\u{137}\x03\x02\x02\x02\u{137}\u{138}\x03\x02\x02\x02\u{138}\
	\u{13a}\x07\x20\x02\x02\u{139}\u{132}\x03\x02\x02\x02\u{139}\u{13a}\x03\
	\x02\x02\x02\u{13a}\u{13c}\x03\x02\x02\x02\u{13b}\u{13d}\x07\x28\x02\x02\
	\u{13c}\u{13b}\x03\x02\x02\x02\u{13c}\u{13d}\x03\x02\x02\x02\u{13d}\u{13e}\
	\x03\x02\x02\x02\u{13e}\u{13f}\x07\x05\x02\x02\u{13f}\u{14c}\x03\x02\x02\
	\x02\u{140}\u{142}\x07\x04\x02\x02\u{141}\u{143}\x07\x28\x02\x02\u{142}\
	\u{141}\x03\x02\x02\x02\u{142}\u{143}\x03\x02\x02\x02\u{143}\u{145}\x03\
	\x02\x02\x02\u{144}\u{146}\x07\x20\x02\x02\u{145}\u{144}\x03\x02\x02\x02\
	\u{145}\u{146}\x03\x02\x02\x02\u{146}\u{148}\x03\x02\x02\x02\u{147}\u{149}\
	\x07\x28\x02\x02\u{148}\u{147}\x03\x02\x02\x02\u{148}\u{149}\x03\x02\x02\
	\x02\u{149}\u{14a}\x03\x02\x02\x02\u{14a}\u{14c}\x07\x05\x02\x02\u{14b}\
	\u{12c}\x03\x02\x02\x02\u{14b}\u{140}\x03\x02\x02\x02\u{14c}\x23\x03\x02\
	\x02\x02\u{14d}\u{158}\x05\x26\x14\x02\u{14e}\u{150}\x07\x28\x02\x02\u{14f}\
	\u{14e}\x03\x02\x02\x02\u{14f}\u{150}\x03\x02\x02\x02\u{150}\u{151}\x03\
	\x02\x02\x02\u{151}\u{153}\x07\x06\x02\x02\u{152}\u{154}\x07\x28\x02\x02\
	\u{153}\u{152}\x03\x02\x02\x02\u{153}\u{154}\x03\x02\x02\x02\u{154}\u{155}\
	\x03\x02\x02\x02\u{155}\u{157}\x05\x26\x14\x02\u{156}\u{14f}\x03\x02\x02\
	\x02\u{157}\u{15a}\x03\x02\x02\x02\u{158}\u{156}\x03\x02\x02\x02\u{158}\
	\u{159}\x03\x02\x02\x02\u{159}\x25\x03\x02\x02\x02\u{15a}\u{158}\x03\x02\
	\x02\x02\u{15b}\u{15c}\x07\x21\x02\x02\u{15c}\u{15e}\x07\x28\x02\x02\u{15d}\
	\u{15b}\x03\x02\x02\x02\u{15d}\u{15e}\x03\x02\x02\x02\u{15e}\u{15f}\x03\
	\x02\x02\x02\u{15f}\u{160}\x05\x2a\x16\x02\u{160}\u{161}\x07\x28\x02\x02\
	\u{161}\u{163}\x05\x28\x15\x02\u{162}\u{164}\x07\x28\x02\x02\u{163}\u{162}\
	\x03\x02\x02\x02\u{163}\u{164}\x03\x02\x02\x02\u{164}\x27\x03\x02\x02\x02\
	\u{165}\u{166}\x07\x2d\x02\x02\u{166}\x29\x03\x02\x02\x02\u{167}\u{168}\
	\x07\x2d\x02\x02\u{168}\x2b\x03\x02\x02\x02\u{169}\u{16a}\x07\x2d\x02\x02\
	\u{16a}\x2d\x03\x02\x02\x02\u{16b}\u{16c}\x07\x2d\x02\x02\u{16c}\x2f\x03\
	\x02\x02\x02\u{16d}\u{16e}\x09\x03\x02\x02\u{16e}\x31\x03\x02\x02\x02\u{16f}\
	\u{170}\x09\x04\x02\x02\u{170}\x33\x03\x02\x02\x02\x44\x35\x39\x3c\x3f\x44\
	\x48\x4c\x4e\x51\x58\x62\x6e\x7e\u{87}\u{8a}\u{8e}\u{91}\u{94}\u{9a}\u{9e}\
	\u{a3}\u{a9}\u{ad}\u{b1}\u{b5}\u{bb}\u{bf}\u{c3}\u{c8}\u{ce}\u{d2}\u{d6}\
	\u{dc}\u{e0}\u{e6}\u{e9}\u{ec}\u{ef}\u{f2}\u{f5}\u{fa}\u{fe}\u{104}\u{108}\
	\u{10e}\u{112}\u{116}\u{11b}\u{11f}\u{124}\u{127}\u{129}\u{12e}\u{132}\u{136}\
	\u{139}\u{13c}\u{142}\u{145}\u{148}\u{14b}\u{14f}\u{153}\u{158}\u{15d}\u{163}";

