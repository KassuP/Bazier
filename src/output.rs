use std::io::{Write, BufWriter};
use std::fs::File;
use crate::Point;


pub fn save_points_to_csv(points: &[Point], filename: &str) -> std::io::Result<()> {
    let file = File::create(filename)?;
    let mut writer = BufWriter::new(file);

    writeln!(writer, "x,y")?;
    for p in points {
        writeln!(writer, "{},{}", p.x, p.y)?;
    }

    Ok(())
}