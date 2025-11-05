use serde_json::from_reader;
use std::fs::File;
use crate::Point;

pub fn load_segments_from_json(path: &str) -> Vec<Vec<Point>> {
    let file = File::open(path).expect("Cannot open file");
    let raw: Vec<Vec<[f64; 2]>> = from_reader(file).expect("Invalid JSON format");
    raw.into_iter()
        .map(|seg| seg.into_iter().map(|p| Point::new(p[0], p[1])).collect())
        .collect()
}
