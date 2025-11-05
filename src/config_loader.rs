use serde::{Deserialize, Serialize};
use std::fs;
// use crate::ball::Ball;
use crate::Ball;


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimConfig {
    pub initial_position: [f64; 2],
    pub initial_velocity: [f64; 2],
    pub radius: f64,
    pub dt: f64,
    pub total_time: f64,
}

/// 从 config.json 读取配置并返回 (Ball, SimConfig)
pub fn load_simulation_from_config(path: &str) -> (Ball, SimConfig) {
    let config_text = fs::read_to_string(path).expect("❌ 无法读取配置文件");
    let config: SimConfig = serde_json::from_str(&config_text).expect("❌ 配置文件解析失败");

    let ball = Ball::new(
        config.initial_position[0],
        config.initial_position[1],
        config.initial_velocity[0],
        config.initial_velocity[1],
        config.radius,
    );

    (ball, config)
}