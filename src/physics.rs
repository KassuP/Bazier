use crate::Point;
use plotly::{Plot, Scatter, common::{Line, Mode, Title}};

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
        
        // 更新速度（先更新速度再更新位置，类似半隐式欧拉法）
        self.particle.velocity.y += self.gravity * self.time_step;
        
        // 更新位置
        self.particle.position.x += self.particle.velocity.x * self.time_step;
        self.particle.position.y += self.particle.velocity.y * self.time_step;
        
        // 检测碰撞并反弹
        self.handle_boundary_collision();
        
        self.time += self.time_step;
    }
    
    fn handle_boundary_collision(&mut self) {
        // 首先检查是否在边界内，如果不在则进行修正
        if !self.is_inside_boundary() {
            self.correct_position();
            return;
        }
        
        // 检查与各条边的碰撞
        for i in 0..self.boundary.len() {
            let p1 = self.boundary[i];
            let p2 = self.boundary[(i + 1) % self.boundary.len()];
            
            if self.check_collision_with_edge(p1, p2) {
                self.handle_edge_collision(p1, p2);
                break; // 一次只处理一个碰撞
            }
        }
    }
    
    fn check_collision_with_edge(&self, p1: Point, p2: Point) -> bool {
        // 计算线段的方向向量
        let edge_vec = Point::new(p2.x - p1.x, p2.y - p1.y);
        let edge_length = (edge_vec.x * edge_vec.x + edge_vec.y * edge_vec.y).sqrt();
        
        if edge_length < f64::EPSILON {
            return false; // 避免除零错误
        }
        
        // 计算粒子到线段起点的向量
        let to_particle = Point::new(
            self.particle.position.x - p1.x,
            self.particle.position.y - p1.y
        );
        
        // 计算投影长度
        let projection = (to_particle.x * edge_vec.x + to_particle.y * edge_vec.y) / edge_length;
        
        // 限制投影在线段范围内
        let clamped_projection = projection.max(0.0).min(edge_length);
        
        // 计算线段上最近的点
        let closest_point = Point::new(
            p1.x + (edge_vec.x / edge_length) * clamped_projection,
            p1.y + (edge_vec.y / edge_length) * clamped_projection
        );
        
        // 计算距离
        let dx = self.particle.position.x - closest_point.x;
        let dy = self.particle.position.y - closest_point.y;
        let distance = (dx * dx + dy * dy).sqrt();
        
        distance < self.particle.radius
    }
    
    fn handle_edge_collision(&mut self, p1: Point, p2: Point) {
        // 计算边的法向量（垂直于边，指向边界外部）
        let edge_vec = Point::new(p2.x - p1.x, p2.y - p1.y);
        let mut normal = Point::new(-edge_vec.y, edge_vec.x); // 旋转90度得到法向量
        
        // 归一化法向量
        let length = (normal.x * normal.x + normal.y * normal.y).sqrt();
        if length > f64::EPSILON {
            normal.x /= length;
            normal.y /= length;
            
            // 确保法向量指向边界外部（通过检查粒子位置）
            let to_particle = Point::new(
                self.particle.position.x - p1.x,
                self.particle.position.y - p1.y
            );
            let dot = to_particle.x * normal.x + to_particle.y * normal.y;
            
            // 如果点积为正，说明法向量指向粒子，需要反转
            if dot > 0.0 {
                normal.x = -normal.x;
                normal.y = -normal.y;
            }
            
            // 计算速度在法向量方向的投影
            let velocity_dot_normal = self.particle.velocity.x * normal.x + 
                                    self.particle.velocity.y * normal.y;
            
            // 只有向边界运动时才反弹
            if velocity_dot_normal < 0.0 {
                // 反射速度
                self.particle.velocity.x -= 2.0 * velocity_dot_normal * normal.x;
                self.particle.velocity.y -= 2.0 * velocity_dot_normal * normal.y;
                
                // 修正位置，确保粒子在边界内
                self.correct_position();
            }
        }
    }
    
    fn correct_position(&mut self) {
        // 找到最近的边界点并将粒子推到边界内
        let mut best_point = self.boundary[0];
        let mut min_distance = f64::MAX;
        
        for &point in &self.boundary {
            let dx = self.particle.position.x - point.x;
            let dy = self.particle.position.y - point.y;
            let distance = dx * dx + dy * dy;
            
            if distance < min_distance {
                min_distance = distance;
                best_point = point;
            }
        }
        
        // 计算方向向量并归一化
        let dx = self.particle.position.x - best_point.x;
        let dy = self.particle.position.y - best_point.y;
        let distance = (dx * dx + dy * dy).sqrt();
        
        if distance > f64::EPSILON {
            let direction = Point::new(dx / distance, dy / distance);
            // 将粒子推到边界上（加上一点偏移避免立即再次碰撞）
            self.particle.position.x = best_point.x + direction.x * (self.particle.radius + 0.001);
            self.particle.position.y = best_point.y + direction.y * (self.particle.radius + 0.001);
        }
    }
    
    fn is_inside_boundary(&self) -> bool {
        if self.boundary.len() < 3 {
            return true; // 不是有效的多边形
        }
        
        let mut crossings = 0;
        let x = self.particle.position.x;
        let y = self.particle.position.y;
        
        for i in 0..self.boundary.len() {
            let p1 = self.boundary[i];
            let p2 = self.boundary[(i + 1) % self.boundary.len()];
            
            // 检查射线与边的交叉
            if ((p1.y <= y && p2.y > y) || (p2.y <= y && p1.y > y)) &&
               (x < p1.x + (y - p1.y) * (p2.x - p1.x) / (p2.y - p1.y)) {
                crossings += 1;
            }
        }
        
        crossings % 2 == 1
    }
    
    pub fn run(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
        }
    }
}

// 绘制函数保持不变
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
    
    // 绘制边界（闭合多边形）
    let mut x_bound: Vec<f64> = boundary.iter().map(|p| p.x).collect();
    let mut y_bound: Vec<f64> = boundary.iter().map(|p| p.y).collect();
    
    // 添加第一个点使多边形闭合
    if let Some(&first) = boundary.first() {
        x_bound.push(first.x);
        y_bound.push(first.y);
    }
    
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
        .mode(Mode::Lines)
        .name("Phase Space")
        .line(Line::new().width(1.0));
    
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
    let mut x_vals = Vec::new();
    let mut y_vals = Vec::new();
    
    // 创建延迟坐标 (x(t), x(t+1))
    for i in 0..phase_space.len().saturating_sub(1) {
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