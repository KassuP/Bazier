use crate::Point;

pub fn quadratic_bezier(p0: Point, p1: Point, p2: Point, num_points: usize) -> Vec<Point> {
    let mut points = Vec::with_capacity(num_points);
    for i in 0..=num_points {
        let t = i as f64 / num_points as f64;
        let x = (1.0 - t).powi(2) * p0.x + 2.0 * (1.0 - t) * t * p1.x + t.powi(2) * p2.x;
        let y = (1.0 - t).powi(2) * p0.y + 2.0 * (1.0 - t) * t * p1.y + t.powi(2) * p2.y;
        points.push(Point { x, y });
    }
    points
}

pub fn cubic_bezier(p0: Point, p1: Point, p2: Point, p3: Point, num_points: usize) -> Vec<Point> {
    let mut points = Vec::with_capacity(num_points);
    for i in 0..=num_points {
        let t = i as f64 / num_points as f64;
        let x = (1.0 - t).powi(3) * p0.x
            + 3.0 * (1.0 - t).powi(2) * t * p1.x
            + 3.0 * (1.0 - t) * t.powi(2) * p2.x
            + t.powi(3) * p3.x;
        let y = (1.0 - t).powi(3) * p0.y
            + 3.0 * (1.0 - t).powi(2) * t * p1.y
            + 3.0 * (1.0 - t) * t.powi(2) * p2.y
            + t.powi(3) * p3.y;
        points.push(Point { x, y });
    }
    points
}

pub fn draw_boundary(segments: Vec<Vec<Point>>, n_per_segment: usize, close: bool) -> Vec<Point> {
    let mut all_pts: Vec<Point> = Vec::new(); // ✅ 指定类型

    for seg in segments.iter() {
        let mut pts = match seg.len() {
            3 => quadratic_bezier(seg[0], seg[1], seg[2], n_per_segment),
            4 => cubic_bezier(seg[0], seg[1], seg[2], seg[3], n_per_segment),
            _ => panic!("Each segment must have 3 or 4 control points."),
        };

        if let Some(last) = all_pts.last().cloned() {
            if let Some(first) = pts.first() {
                if (last.x - first.x).abs() < 1e-9 && (last.y - first.y).abs() < 1e-9 {
                    pts.remove(0);
                }
            }
        }

        all_pts.append(&mut pts);
    }

    if close {
        if let Some(first) = all_pts.first().cloned() {
            all_pts.push(first);
        }
    }

    all_pts
}