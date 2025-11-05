use crate::Point;
use plotly::{Plot, Scatter, common::{Line, Mode, Title}};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub position: Point,
    pub velocity: Point,
    pub mass: f64,
    pub radius: f64,
}

pub struct Simulation {
    pub particle: Particle,
    pub boundary: Vec<Point>,
    pub gravity: f64,
    pub time_step: f64,
    pub time: f64,
    pub trajectory: Vec<Point>,
    pub phase_space: Vec<(f64, f64)>, // (position, velocity)
}

impl Simulation {
    pub fn new(particle: Particle, boundary: Vec<Point>, gravity: f64, time_step: f64) -> Self {
        Self {
            particle,
            boundary,
            gravity,
            time_step,
            time: 0.0,
            trajectory: Vec::new(),
            phase_space: Vec::new(),
        }
    }

    pub fn step(&mut self) {
        // 保存当前状态
        self.trajectory.push(self.particle.position);
        self.phase_space.push((self.particle.position.x, self.particle.velocity.x));
        
        // 更新位置
        self.particle.position.x += self.particle.velocity.x * self.time_step;
        self.particle.position.y += self.particle.velocity.y * self.time_step;
        
        // 应用重力
        self.particle.velocity.y += self.gravity * self.time_step;
        
        // 检测碰撞并反弹
        self.handle_boundary_collision();
        
        self.time += self.time_step;
    }
    
    fn handle_boundary_collision(&mut self) {
        let mut collided = false;
        
        // 简单边界碰撞检测 - 假设边界是凸多边形
        for i in 0..self.boundary.len() {
            let p1 = self.boundary[i];
            let p2 = self.boundary[(i + 1) % self.boundary.len()];
            
            // 计算线段方程 Ax + By + C = 0
            let a = p2.y - p1.y;
            let b = p1.x - p2.x;
            let c = p2.x * p1.y - p1.x * p2.y;
            
            // 点到直线的距离
            let distance = (a * self.particle.position.x + b * self.particle.position.y + c).abs() / 
                          (a * a + b * b).sqrt();
            
            if distance < self.particle.radius {
                // 计算法向量
                let norm = (a * a + b * b).sqrt();
                let normal = Point::new(a / norm, b / norm);
                
                // 反射速度
                let dot_product = self.particle.velocity.x * normal.x + 
                                 self.particle.velocity.y * normal.y;
                
                self.particle.velocity.x -= 2.0 * dot_product * normal.x;
                self.particle.velocity.y -= 2.0 * dot_product * normal.y;
                
                // 稍微调整位置以避免卡在边界
                self.particle.position.x += normal.x * (self.particle.radius - distance) * 1.1;
                self.particle.position.y += normal.y * (self.particle.radius - distance) * 1.1;
                
                collided = true;
                break;
            }
        }
        
        // 如果没有与边界碰撞，检查是否在边界外（使用射线法）
        if !collided && !self.is_inside_boundary() {
            // 如果在边界外，找到最近边界点并反弹
            let nearest_point = self.find_nearest_boundary_point();
            let dx = self.particle.position.x - nearest_point.x;
            let dy = self.particle.position.y - nearest_point.y;
            let distance = (dx * dx + dy * dy).sqrt();
            
            if distance > 0.0 {
                let normal = Point::new(dx / distance, dy / distance);
                
                // 反射速度
                let dot_product = self.particle.velocity.x * normal.x + 
                                 self.particle.velocity.y * normal.y;
                
                self.particle.velocity.x -= 2.0 * dot_product * normal.x;
                self.particle.velocity.y -= 2.0 * dot_product * normal.y;
                
                // 调整位置
                self.particle.position.x = nearest_point.x + normal.x * self.particle.radius * 1.1;
                self.particle.position.y = nearest_point.y + normal.y * self.particle.radius * 1.1;
            }
        }
    }
    
    fn is_inside_boundary(&self) -> bool {
        // 使用射线法判断点是否在多边形内部
        let mut inside = false;
        let x = self.particle.position.x;
        let y = self.particle.position.y;
        
        for i in 0..self.boundary.len() {
            let p1 = self.boundary[i];
            let p2 = self.boundary[(i + 1) % self.boundary.len()];
            
            if ((p1.y > y) != (p2.y > y)) && 
               (x < (p2.x - p1.x) * (y - p1.y) / (p2.y - p1.y) + p1.x) {
                inside = !inside;
            }
        }
        
        inside
    }
    
    fn find_nearest_boundary_point(&self) -> Point {
        let mut min_distance = f64::MAX;
        let mut nearest_point = Point::new(0.0, 0.0);
        
        for &point in &self.boundary {
            let dx = self.particle.position.x - point.x;
            let dy = self.particle.position.y - point.y;
            let distance = dx * dx + dy * dy;
            
            if distance < min_distance {
                min_distance = distance;
                nearest_point = point;
            }
        }
        
        nearest_point
    }
    
    pub fn run(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
        }
    }
}

// 绘制函数
pub fn plot_trajectory(trajectory: &[Point], boundary: &[Point], output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut plot = Plot::new();
    
    // 绘制轨迹
    let x_traj: Vec<f64> = trajectory.iter().map(|p| p.x).collect();
    let y_traj: Vec<f64> = trajectory.iter().map(|p| p.y).collect();
    
    let trace_traj = Scatter::new(x_traj, y_traj)
        .mode(Mode::Lines)
        .name("Trajectory")
        .line(Line::new().width(1.0));
    
    plot.add_trace(trace_traj);
    
    // 绘制边界
    let x_bound: Vec<f64> = boundary.iter().map(|p| p.x).collect();
    let y_bound: Vec<f64> = boundary.iter().map(|p| p.y).collect();
    
    let trace_bound = Scatter::new(x_bound, y_bound)
        .mode(Mode::Lines)
        .name("Boundary")
        .line(Line::new().width(2.0));
    
    plot.add_trace(trace_bound);
    
    // 保存
    plot.write_html(output_path);
    println!("Trajectory plot saved to: {}", output_path);
    
    Ok(())
}

pub fn plot_phase_space(phase_space: &[(f64, f64)], output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let x_vals: Vec<f64> = phase_space.iter().map(|(x, _)| *x).collect();
    let y_vals: Vec<f64> = phase_space.iter().map(|(_, y)| *y).collect();
    
    let trace = Scatter::new(x_vals, y_vals)
        .mode(Mode::Markers)
        .name("Phase Space")
        .marker(plotly::common::Marker::new().size(2));
    
    let mut plot = Plot::new();
    plot.add_trace(trace);
    
    let layout = plotly::Layout::new()
        .title(Title::new("Phase Space (Position vs Velocity)"))
        .x_axis(plotly::layout::Axis::new().title(Title::new("Position X")))
        .y_axis(plotly::layout::Axis::new().title(Title::new("Velocity X")));
    
    plot.set_layout(layout);
    plot.write_html(output_path);
    println!("Phase space plot saved to: {}", output_path);
    
    Ok(())
}

pub fn plot_attractor(phase_space: &[(f64, f64)], output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 简单的吸引子可视化 - 使用延迟坐标
    let mut x_vals = Vec::new();
    let mut y_vals = Vec::new();
    
    // 创建延迟坐标 (x(t), x(t+1))
    for i in 0..phase_space.len() - 1 {
        x_vals.push(phase_space[i].0);
        y_vals.push(phase_space[i + 1].0);
    }
    
    let trace = Scatter::new(x_vals, y_vals)
        .mode(Mode::Markers)
        .name("Attractor")
        .marker(plotly::common::Marker::new().size(2));
    
    let mut plot = Plot::new();
    plot.add_trace(trace);
    
    let layout = plotly::Layout::new()
        .title(Title::new("Attractor (Delay Coordinates)"))
        .x_axis(plotly::layout::Axis::new().title(Title::new("x(t)")))
        .y_axis(plotly::layout::Axis::new().title(Title::new("x(t+1)")));
    
    plot.set_layout(layout);
    plot.write_html(output_path);
    println!("Attractor plot saved to: {}", output_path);
    
    Ok(())
}