use plotly::{Plot, Scatter, common::{Mode, Line, Marker}};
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
    // plot.write_html(output_path.clone());

    println!("✅ 轨迹图已保存到：{}", output_path);
    Ok(())
}

pub fn plot_trajectory_from_csv(
    input_csv: &str,
    output_dir: &str,
    file_name: &str,
) -> Result<(), Box<dyn Error>>{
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
        // 这里列的索引是从 0 开始：
        // Step=0, x=1, y=2, vx=3, vy=4, Inside=5
        let x: f64 = record[1].parse()?;  
        let y: f64 = record[2].parse()?;  
        x_vals.push(x);
        y_vals.push(y);
    }
    
    // 绘制轨迹
    // ##########################################
    let trace = Scatter::new(x_vals, y_vals)
        .mode(Mode::Lines)
        .name("Trajectory")
        .line(Line::new().width(1.0));

    let mut plot = Plot::new();
    // draw_csv_trajectory("src/data/output.csv","src/plot","bezier").expect("Failed to save html");
    plot.add_trace(trace);

    // #############################################
    // 构造保存路径
    let output_path = format!("{}/{}.html", output_dir, file_name);

    // 保存 HTML 文件
    plot.write_html(output_path.clone());

    println!("✅ 轨迹图已保存到：{}", output_path);
    Ok(())
}

pub fn plot_two_trajectories(
    csv1: &str,
    csv2: &str,
    output_dir: &str,
    file_name: &str,
) -> Result<(), Box<dyn Error>> {
    if !Path::new(output_dir).exists() {
        std::fs::create_dir_all(output_dir)?;
    }

    // ---------- 读取第一个轨迹 ----------
    let mut rdr1 = ReaderBuilder::new()
        .has_headers(true)
        .from_path(csv1)?;
    let mut x1 = Vec::new();
    let mut y1 = Vec::new();
    for result in rdr1.records() {
        let record = result?;
        let x: f64 = record[0].parse()?;
        let y: f64 = record[1].parse()?;
        x1.push(x);
        y1.push(y);
    }

    // ---------- 读取第二个轨迹 ----------
    let mut rdr2 = ReaderBuilder::new()
        .has_headers(true)
        .from_path(csv2)?;
    let mut x2 = Vec::new();
    let mut y2 = Vec::new();
    for result in rdr2.records() {
        let record = result?;
        let x: f64 = record[1].parse()?; // 第二个文件的列顺序不同
        let y: f64 = record[2].parse()?;
        x2.push(x);
        y2.push(y);
    }

    // ---------- 构建绘图 ----------
    let trace1 = Scatter::new(x1, y1)
        .mode(Mode::Lines)
        .name("Boundary")
        .line(Line::new().width(0.5).color("blue")); // ✅ 蓝色边界

    // let trace2 = Scatter::new(x2, y2)
    let trace2 = Scatter::new(x2.clone(), y2.clone())
        .mode(Mode::Lines)
        .name("Ball trajectory")
        .line(Line::new().width(0.5).color("orange")); // ✅ 红色轨迹

        // ---------- 起点和终点标记 ----------
    let start_trace = Scatter::new(vec![x2[0]], vec![y2[0]])
        .mode(Mode::Markers)
        .name("Start")
        .marker(Marker::new().color("green").size(8));

    let end_trace = Scatter::new(vec![*x2.last().unwrap()], vec![*y2.last().unwrap()])
        .mode(Mode::Markers)
        .name("End")
        .marker(Marker::new().color("red").size(8));
    
    let mut plot = Plot::new();
    plot.add_trace(trace1);
    plot.add_trace(trace2);
    plot.add_trace(start_trace);
    plot.add_trace(end_trace);

    let output_path = format!("{}/{}.html", output_dir, file_name);
    plot.write_html(output_path.clone());
    println!("✅ 双轨迹图已保存到：{}", output_path);
    Ok(())
}

pub fn plot_phase_from_csv(
    input_csv: &str,
    output_dir: &str,
    file_name: &str,
) -> Result<(), Box<dyn Error>>{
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
        // 这里列的索引是从 0 开始：
        // Step=0, x=1, y=2, vx=3, vy=4, Inside=5
        let x: f64 = record[1].parse()?;  
        let y: f64 = record[3].parse()?;  
        x_vals.push(x);
        y_vals.push(y);
    }
    
    // 绘制轨迹
    // ##########################################
    let trace = Scatter::new(x_vals, y_vals)
        .mode(Mode::Markers)
        .name("PhaseX");
  

    let mut plot = Plot::new();
    // draw_csv_trajectory("src/data/output.csv","src/plot","bezier").expect("Failed to save html");
    plot.add_trace(trace);

    // #############################################
    // 构造保存路径
    let output_path = format!("{}/{}.html", output_dir, file_name);

    // 保存 HTML 文件
    plot.write_html(output_path.clone());

    println!("✅ 轨迹图已保存到：{}", output_path);
    Ok(())
}
