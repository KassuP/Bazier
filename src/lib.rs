pub mod bezier;
pub mod output;
pub mod segments;
pub mod plot;  // 添加这一行
pub mod physics;  // 添加这一行
pub mod config_loader;

use nalgebra::Vector2;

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

#[derive(Debug, Clone)]
pub struct Ball {
    /// 位置 (x, y)
    pub position: Vector2<f64>,
    /// 速度 (vx, vy)
    pub velocity: Vector2<f64>,
    /// 小球半径（默认可设为 0）
    pub radius: f64,
}

impl Ball {
    /// 创建一个新小球
    pub fn new(x: f64, y: f64, vx: f64, vy: f64, radius: f64) -> Self {
        Ball {
            position: Vector2::new(x, y),
            velocity: Vector2::new(vx, vy),
            radius,
        }
    }
}
