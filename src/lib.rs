pub mod bezier;
pub mod output;
pub mod segments;
pub mod plot;  // 添加这一行
pub mod physics;  // 添加这一行

// 定义点结构
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
}
