use nalgebra::Vector2;
use plotters::prelude::*;

/// 二次贝塞尔曲线
fn bezier_point(p0: Vector2<f64>, p1: Vector2<f64>, p2: Vector2<f64>, t: f64) -> Vector2<f64> {
    (1.0 - t).powi(2) * p0 + 2.0 * (1.0 - t) * t * p1 + t.powi(2) * p2
}

/// 贝塞尔曲线的切向量
fn bezier_tangent(p0: Vector2<f64>, p1: Vector2<f64>, p2: Vector2<f64>, t: f64) -> Vector2<f64> {
    2.0 * (1.0 - t) * (p1 - p0) + 2.0 * t * (p2 - p1)
}

/// 计算法向量（二维垂直）
fn normal_vector(tangent: Vector2<f64>) -> Vector2<f64> {
    Vector2::new(-tangent.y, tangent.x).normalize()
}

/// 计算球与贝塞尔曲线最近点
fn closest_point_on_bezier(p0: Vector2<f64>, p1: Vector2<f64>, p2: Vector2<f64>, point: Vector2<f64>) -> (Vector2<f64>, Vector2<f64>) {
    let mut min_dist = f64::MAX;
    let mut closest = p0;
    let mut normal = Vector2::new(0.0,0.0);
    for i in 0..100 {
        let t = i as f64 / 99.0;
        let pt = bezier_point(p0, p1, p2, t);
        let tangent = bezier_tangent(p0, p1, p2, t);
        let dist = (pt - point).norm();
        if dist < min_dist {
            min_dist = dist;
            closest = pt;
            normal = normal_vector(tangent);
        }
    }
    (closest, normal)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 设置贝塞尔曲线
    let p0 = Vector2::new(100.0, 100.0);
    let p1 = Vector2::new(300.0, 400.0);
    let p2 = Vector2::new(500.0, 100.0);

    // 球初始位置和速度
    let mut ball_pos = Vector2::new(200.0, 150.0);
    let mut ball_vel = Vector2::new(2.0, 3.0);

    let mut traj: Vec<(f64,f64)> = vec![];
    let mut phase_space: Vec<(f64,f64)> = vec![];

    let dt = 1.0; // 时间步长
    let steps = 1000;

    for _ in 0..steps {
        // 更新位置
        ball_pos += ball_vel * dt;

        // 碰撞检测
        let (closest, normal) = closest_point_on_bezier(p0, p1, p2, ball_pos);
        let distance = (ball_pos - closest).norm();
        if distance < 5.0 { // 假设球半径=5
            // 反弹
            ball_vel = ball_vel - 2.0 * ball_vel.dot(&normal) * normal;
        }

        traj.push((ball_pos.x, ball_pos.y));
        phase_space.push((ball_pos.x, ball_vel.x));
    }

    // 绘制轨迹图
    let root = BitMapBackend::new("trajectory.png", (600, 500)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .margin(10)
        .caption("Ball Trajectory", ("sans-serif", 20))
        .x_label_area_size(30)
        .y_label_area_size(30)
        .build_cartesian_2d(0.0..600.0, 0.0..500.0)?;

    chart.configure_mesh().draw()?;

    // 绘制贝塞尔曲线
    let bezier_points: Vec<(f64,f64)> = (0..200)
        .map(|i| {
            let t = i as f64 / 199.0;
            let pt = bezier_point(p0,p1,p2,t);
            (pt.x, pt.y)
        })
        .collect();
    chart.draw_series(LineSeries::new(bezier_points, &RED))?;

    // 绘制球轨迹
    chart.draw_series(LineSeries::new(traj, &BLUE))?;

    // 绘制相空间图
    let root2 = BitMapBackend::new("phase_space.png", (600,500)).into_drawing_area();
    root2.fill(&WHITE)?;
    let mut chart2 = ChartBuilder::on(&root2)
        .margin(10)
        .caption("Phase Space (x vs vx)", ("sans-serif", 20))
        .x_label_area_size(30)
        .y_label_area_size(30)
        .build_cartesian_2d(0.0..600.0, -5.0..5.0)?;
    chart2.configure_mesh().draw()?;
    chart2.draw_series(LineSeries::new(phase_space, &GREEN))?;

    println!("Simulation finished. Output: trajectory.png, phase_space.png");
    Ok(())
}
