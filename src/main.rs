use beizier::segments::load_segments_from_json;
use beizier::bezier::draw_boundary;
use beizier::output::save_points_to_csv;
use beizier::plot::draw_csv_trajectory;
// use beizier::physics::{Particle, Simulation, plot_trajectory, plot_phase_space, plot_attractor};
use std::fs;
use beizier::config_loader::{SimConfig, load_simulation_from_config};  // ✅ 修正导入路径
use beizier::Ball;  // ✅ 从 lib.rs 导入 Ball
// use std::fs;
use beizier::physics::{load_boundary_from_csv, is_inside_boundary,simulate_motion};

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

    simulate_motion(&mut ball, &boundary_tuples, 0.1, 100);
}