use crate::Ball;
use csv::{ReaderBuilder, WriterBuilder};
use std::error::Error;

/// 读取边界点 (x, y)
pub fn load_boundary_from_csv(path: &str) -> Result<Vec<(f64, f64)>, Box<dyn Error>> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_path(path)?;
    let mut points = Vec::new();

    for result in rdr.records() {
        let record = result?;
        let x: f64 = record[0].parse()?;
        let y: f64 = record[1].parse()?;
        points.push((x, y));
    }
    Ok(points)
}

/// 检测小球是否在边界内（射线法）
pub fn is_inside_boundary(ball: &Ball, boundary_points: &[(f64, f64)]) -> bool {
    let (x, y) = (ball.position.x, ball.position.y);
    let mut inside = false;

    for i in 0..boundary_points.len() {
        let (x1, y1) = boundary_points[i];
        let (x2, y2) = boundary_points[(i + 1) % boundary_points.len()];

        // 判断射线是否与边界线段相交
        let intersect = ((y1 > y) != (y2 > y))
            && (x < (x2 - x1) * (y - y1) / (y2 - y1 + f64::EPSILON) + x1);

        if intersect {
            inside = !inside;
        }
    }

    inside
}

/// 计算点到线段的距离及法线
fn nearest_segment_normal(x: f64, y: f64, boundary: &[(f64, f64)]) -> (usize, (f64, f64)) {
    let mut min_dist = f64::MAX;
    let mut nearest_normal = (0.0, 0.0);
    let mut nearest_index = 0;

    for i in 0..boundary.len() {
        let (x1, y1) = boundary[i];
        let (x2, y2) = boundary[(i + 1) % boundary.len()];

        let dx = x2 - x1;
        let dy = y2 - y1;

        // 投影比例 t
        let t = ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy + f64::EPSILON);
        let t_clamped = t.clamp(0.0, 1.0);

        let px = x1 + t_clamped * dx;
        let py = y1 + t_clamped * dy;

        let dist = ((x - px).powi(2) + (y - py).powi(2)).sqrt();

        if dist < min_dist {
            min_dist = dist;
            nearest_index = i;

            // 法线 = 边界方向的垂直方向
            let mut nx = -dy;
            let mut ny = dx;
            let len = (nx * nx + ny * ny).sqrt() + f64::EPSILON;
            nx /= len;
            ny /= len;
            nearest_normal = (nx, ny);
        }
    }

    (nearest_index, nearest_normal)
}


pub fn simulate_motion(ball: &mut Ball, boundary_points: &[(f64, f64)], dt: f64, steps: usize) {
    let mut was_inside = is_inside_boundary(ball, boundary_points);
    for step in 0..steps {
        // 更新位置
        ball.position.x += ball.velocity.x * dt;
        ball.position.y += ball.velocity.y * dt;

        // 判断是否在边界内
        let inside = is_inside_boundary(ball, boundary_points);

        // 输出状态信息
        println!(
            "Step {:>3}: 位置=({:.3}, {:.3}) | 速度=({:.3}, {:.3}) | 在边界内={}",
            step, 
            ball.position.x,
            ball.position.y,
            ball.velocity.x,
            ball.velocity.y,
            inside
        );

        // 如果上一步在边界内，这一步出界 -> 发生反射
        if was_inside && !inside {
            let (_, (nx, ny)) = nearest_segment_normal(ball.position.x, ball.position.y, boundary_points);

            // 原速度向量
            let vx = ball.velocity.x;
            let vy = ball.velocity.y;

            // 点乘
            let dot = vx * nx + vy * ny;

            // 反射公式 v' = v - 2*(v·n)*n
            ball.velocity.x = vx - 2.0 * dot * nx;
            ball.velocity.y = vy - 2.0 * dot * ny;

            println!("💥 碰撞！反射后速度=({:.3}, {:.3})", ball.velocity.x, ball.velocity.y);
        }
        was_inside = inside;
    }
}

pub fn simulate_motion_to_csv(
    ball: &mut Ball,
    boundary_points: &[(f64, f64)],
    dt: f64,
    steps: usize,
    output_path: &str,
) -> Result<(), Box<dyn Error>> {
    let mut was_inside = is_inside_boundary(ball, boundary_points);

    // 创建 CSV writer
    let mut wtr = WriterBuilder::new().from_path(output_path)?;

    // 写表头
    wtr.write_record(&["Step", "x", "y", "vx", "vy", "Inside"])?;

    for step in 0..steps {
        // 更新位置
        ball.position.x += ball.velocity.x * dt;
        ball.position.y += ball.velocity.y * dt;

        let inside = is_inside_boundary(ball, boundary_points);

        // 写入数据
        wtr.write_record(&[
            step.to_string(),
            format!("{:.6}", ball.position.x),
            format!("{:.6}", ball.position.y),
            format!("{:.6}", ball.velocity.x),
            format!("{:.6}", ball.velocity.y),
            inside.to_string(),
        ])?;

        // 输出状态信息
        println!(
            "Step {:>3}: 位置=({:.3}, {:.3}) | 速度=({:.3}, {:.3}) | 在边界内={}",
            step,
            ball.position.x,
            ball.position.y,
            ball.velocity.x,
            ball.velocity.y,
            inside
        );

        // 若发生反射
        if was_inside && !inside {
            let (_, (nx, ny)) = nearest_segment_normal(ball.position.x, ball.position.y, boundary_points);

            let vx = ball.velocity.x;
            let vy = ball.velocity.y;
            let dot = vx * nx + vy * ny;

            ball.velocity.x = vx - 2.0 * dot * nx;
            ball.velocity.y = vy - 2.0 * dot * ny;

            println!("💥 碰撞！反射后速度=({:.3}, {:.3})", ball.velocity.x, ball.velocity.y);
        }

        was_inside = inside;
    }

    wtr.flush()?;
    println!("✅ 轨迹已保存到 {}", output_path);

    Ok(())
}

pub fn simulate_motion_dissipative(
    ball: &mut Ball,
    boundary_points: &[(f64, f64)],
    dt: f64,
    steps: usize,
    g: f64,
    friction: f64,
    restitution: f64, // 碰撞恢复系数 (0~1)
    output_path: &str,
) -> Result<(), Box<dyn Error>> {
    use csv::WriterBuilder;

    let mut wtr = WriterBuilder::new().from_path(output_path)?;
    wtr.write_record(&["Step", "x", "y", "vx", "vy", "Inside"])?;

    let mut was_inside = is_inside_boundary(ball, boundary_points);

    for step in 0..steps {
        // === 力与加速度 ===
        let ax = -friction * ball.velocity.x;
        let ay = -g - friction * ball.velocity.y;

        // === 更新速度 ===
        ball.velocity.x += ax * dt;
        ball.velocity.y += ay * dt;

        // === 更新位置 ===
        ball.position.x += ball.velocity.x * dt;
        ball.position.y += ball.velocity.y * dt;

        let inside = is_inside_boundary(ball, boundary_points);

        // 写入轨迹
        wtr.write_record(&[
            step.to_string(),
            format!("{:.6}", ball.position.x),
            format!("{:.6}", ball.position.y),
            format!("{:.6}", ball.velocity.x),
            format!("{:.6}", ball.velocity.y),
            inside.to_string(),
        ])?;

        // === 边界反射 ===
        if was_inside && !inside {
            let (_, (nx, ny)) = nearest_segment_normal(ball.position.x, ball.position.y, boundary_points);

            let vx = ball.velocity.x;
            let vy = ball.velocity.y;
            let dot = vx * nx + vy * ny;

            // 部分弹性反射
            ball.velocity.x = restitution * (vx - 2.0 * dot * nx);
            ball.velocity.y = restitution * (vy - 2.0 * dot * ny);

            println!(
                "💥 碰撞！反射后速度=({:.3}, {:.3})",
                ball.velocity.x, ball.velocity.y
            );
        }

        was_inside = inside;
    }

    wtr.flush()?;
    println!("✅ 轨迹已保存到 {}", output_path);

    Ok(())
}
