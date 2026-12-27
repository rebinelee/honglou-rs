//! 一块石头，十二卷，一百二十回。所有入口都从青埂峰开始演算。
#![forbid(unsafe_code)]

mod book;
mod render;

pub use book::{入梦, 页};
pub use render::{全书, 回次, 网页};
