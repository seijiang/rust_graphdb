# 命名规范
Rust对于"type-level"的构造(类型、特征)倾向于使用驼峰命名法，对于"value-level"的构造倾向于以使用蛇形命名法。

| Item | Convention |
| ---- | ---------- |
| 包 Crates | `snake_case` (but prefer single word) |
| 模块 Modules | `snake_case` |
| 类型 Types | `UpperCamelCase` |
| 特征 Traits | `UpperCamelCase` |
| 枚举类型 Enum variants | `UpperCamelCase` |
| 函数 Functions | `snake_case` |
| 方法 Methods | `snake_case` |
| 通用构造器 General constructors | `new` or `with_more_details` |
| 转换构造器 Conversion constructors | `from_some_other_type` |
| 局部变量 Local variables | `snake_case` |
| 静态变量 Static variables | `SCREAMING_SNAKE_CASE` |
| 常量 Constant variables | `SCREAMING_SNAKE_CASE` |
| 类型参数 Type parameters | concise `UpperCamelCase`, usually single uppercase letter: `T` |
| 说明周期 Lifetimes | short, lowercase: `'a` |

## 注意点

- 对于`驼峰命名法`，复合词缩略形式视作一个单词，只对首字母大学，例如使用`Uuid`而不是`UUID`。
- 对于`蛇形命名法`，复合词缩略形式用全小写，例如`is_xid_start`。

- 对于`驼峰命名法`，名称的多个数字可以用`_`分隔，例如使用`Windows10_1709`，而不是`Windows101709`。

- 对于 `蛇形命名法` 或 `全大写的蛇形命名法`, 除了最后一个单词外，其余部分不能使用单个单词，例如使用`btree_map` 而不是 `b_tree_map`，使用 `PI_2` 而不是 `PI2`。

- 同一个crate中标识符使用统一的词序，例如都按`动词-谓语-error`顺序来命名错误类型时，比如“解析地址错误”类型，为了保持词性一致，应该使用`ParseAddrError`名称，而不是`AddrParseError`

# 注释
尽量使用行注释(`//`或`///`)。对于文档注释，仅在编写模块级文档时使用`//!`，在其他情况使用`///`更好。例如：

对于模块级文档，来自于 Rust 标准库`std::vec`：
```
#![allow(unused)]
fn main() {
//! # The Rust core allocation and collections library
//!
//! This library provides smart pointers and collections for managing
//! heap-allocated values.
//!
//! This library, like libcore, normally doesn’t need to be used directly
//! since its contents are re-exported in the [`std` crate](../std/index.html).
//! Crates that use the `#![no_std]` attribute however will typically
//! not depend on `std`, so they’d use this crate instead.
//!
//! ## Boxed values
//!
//! The [`Box`] type is a smart pointer type. There can only be one owner of a
//! [`Box`], and the owner can decide to mutate the contents, which live on the
//! heap.
}
```
对于普通文档注释示例，来自标准库`Vec::new`方法：
```
/// Constructs a new, empty `Vec<T>`.
///
/// The vector will not allocate until elements are pushed onto it.
///
/// # Examples
///
/// ```
/// # #![allow(unused_mut)]
/// let mut vec: Vec<i32> = Vec::new();
/// ```
#[inline]
#[rustc_const_stable(feature = "const_vec_new", since = "1.39.0")]
#[stable(feature = "rust1", since = "1.0.0")]
pub const fn new() -> Self {
    Vec { buf: RawVec::NEW, len: 0 }
}
```
# 参考文档
[Rust 编码规范V 1.0](https://rust-coding-guidelines.github.io/rust-coding-guidelines-zh/safe-guides/code_style/comments/P.CMT.01.html)
