use beizier::segments::load_segments_from_json;
use beizier::bezier::draw_boundary;
use beizier::output::save_points_to_csv;
use beizier::plot::{draw_csv_trajectory,plot_trajectory_from_csv,plot_two_trajectories,plot_phase_from_csv};
// use beizier::physics::{Particle, Simulation, plot_trajectory, plot_phase_space, plot_attractor};
use std::fs;
use beizier::config_loader::{SimConfig, load_simulation_from_config};  // ✅ 修正导入路径
use beizier::Ball;  // ✅ 从 lib.rs 导入 Ball
// use std::fs;
use beizier::physics::{load_boundary_from_csv, is_inside_boundary,simulate_motion,simulate_motion_to_csv,simulate_motion_dissipative};

fn main(){
    let segments = load_segments_from_json("bazierconfig.json");
    let boundary = draw_boundary(segments, 50, false);
    save_points_to_csv(&boundary, "src/data/output.csv").expect("Failed to save CSV");
    draw_csv_trajectory("src/data/output.csv","src/plot","bezier").expect("Failed to save html");

    let (mut ball, config) = load_simulation_from_config("ballconfig.json");
    // println!("✅ Ball initialized successfully!");
    // println!("Position = ({:.3}, {:.3})", ball.position.x, ball.position.y);
    // println!("Velocity = ({:.3}, {:.3})", ball.velocity.x, ball.velocity.y);
    // println!("Radius   = {:.3}", ball.radius);
    
    // 将 Point 转换为 (f64, f64)
    let boundary_tuples: Vec<(f64, f64)> = boundary.iter().map(|p| (p.x, p.y)).collect();
    let inside = is_inside_boundary(&ball, &boundary_tuples);
    println!(
        "Ball position = ({:.3}, {:.3}) → Inside boundary? {}",
        ball.position.x, ball.position.y, inside
    );

    simulate_motion_to_csv(&mut ball, &boundary_tuples, config.dt, 100000, "src/data/ball_trajectory.csv")
        .expect("运动模拟失败");
    
    // simulate_motion_dissipative(
    //     &mut ball,
    //     &boundary_tuples,
    //     0.01,       // dt
    //     20000,      // steps
    //     9.8,        // g
    //     0.05,       // friction 系数
    //     0.9,        // restitution (弹性恢复)
    //     "src/data/gmusimu.csv"
    //     ).expect("运动模拟失败");
        
    // plot_trajectory_from_csv("src/data/ball_trajectory.csv", "src/plot", "ball_trajectory").expect("绘制轨迹失败");
    plot_two_trajectories(
        "src/data/output.csv",           // 边界
        "src/data/ball_trajectory.csv",  // 小球轨迹
        "src/plot",
        "combined_plot"
    ).expect("绘制失败");
    plot_phase_from_csv("src/data/ball_trajectory.csv", "src/plot", "phaseX").expect("绘制轨迹失败");
}