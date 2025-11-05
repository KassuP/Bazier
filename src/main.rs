use beizier::segments::load_segments_from_json;
use beizier::bezier::draw_boundary;
use beizier::output::save_points_to_csv;
use beizier::plot::draw_csv_trajectory;
use beizier::physics::{Particle, Simulation, plot_trajectory, plot_phase_space, plot_attractor};
use std::fs;

fn main(){
    let segments = load_segments_from_json("bazierconfig.json");
    let boundary = draw_boundary(segments, 50, false);
    save_points_to_csv(&boundary, "src/data/output.csv").expect("Failed to save CSV");
    draw_csv_trajectory("src/data/output.csv","src/plot","bezier").expect("Failed to save html");

    let center_x = boundary.iter().map(|p| p.x).sum::<f64>() / boundary.len() as f64;
    let center_y = boundary.iter().map(|p| p.y).sum::<f64>() / boundary.len() as f64;
    // 创建粒子（小球）
    let particle = beizier::physics::Particle {
        position: beizier::Point::new(center_x, center_y), // 初始位置在边界中心
        velocity: beizier::Point::new(0.6, 0.1), // 初始速度
        mass: 1.0,
        radius: 0.02,
    };
    
    // 创建模拟
    let mut simulation = Simulation::new(
        particle,
        boundary,
        0.0, // 重力 - 设为0表示无重力理想运动
        0.1, // 时间步长
    );
    
    // 运行模拟
    simulation.run(10000); // 运行10000步
    
    // 绘制轨迹
    plot_trajectory(&simulation.trajectory, &simulation.boundary, "src/plot/trajectory.html").expect("Failed to save html");
    
    // 绘制相空间
    plot_phase_space(&simulation.phase_space, "src/plot/phase_space.html").expect("Failed to save html");
    
    // 绘制吸引子
    plot_attractor(&simulation.phase_space, "src/plot/attractor.html").expect("Failed to save html");
    
    // 保存轨迹数据
    save_points_to_csv(&simulation.trajectory, "data/trajectory.csv").expect("Failed to save csv");
}