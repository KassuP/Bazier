use plotly::{Plot, Scatter, common::Mode};
use csv::ReaderBuilder;
use std::{error::Error, path::Path};

/// 从 CSV 文件读取轨迹，绘制并保存为 HTML 文件
///
/// # 参数
/// - `input_csv`: 输入的 CSV 文件路径（含坐标数据）
/// - `output_dir`: 输出目录（保存 HTML 文件的位置）
/// - `file_name`: 输出文件名（不需要加扩展名）
///
/// # CSV 格式要求
/// 文件应包含两列：x, y（或第一行是标题）
pub fn draw_csv_trajectory(
    input_csv: &str,
    output_dir: &str,
    file_name: &str,
) -> Result<(), Box<dyn Error>> {
    // 检查输出目录是否存在，不存在则创建
    if !Path::new(output_dir).exists() {
        std::fs::create_dir_all(output_dir)?;
    }

    // 读取 CSV 数据
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_path(input_csv)?;
    
    let mut x_vals = Vec::new();
    let mut y_vals = Vec::new();

    for result in rdr.records() {
        let record = result?;
        let x: f64 = record[0].parse()?;
        let y: f64 = record[1].parse()?;
        x_vals.push(x);
        y_vals.push(y);
    }

    // 绘制轨迹
    let trace = Scatter::new(x_vals, y_vals)
        .mode(Mode::LinesMarkers)
        .name("Trajectory");

    let mut plot = Plot::new();
    plot.add_trace(trace);

    // 构造保存路径
    let output_path = format!("{}/{}.html", output_dir, file_name);

    // 保存 HTML 文件
    plot.write_html(output_path.clone());

    println!("✅ 轨迹图已保存到：{}", output_path);
    Ok(())
}
