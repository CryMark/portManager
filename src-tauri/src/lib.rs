mod commands;

// use tauri::Manager;
use commands::port::list_ports;
use commands::port::restart_winnet_service;
use commands::port::release_port;
use commands::port::get_dynamic_port_range;
use commands::port::set_dynamic_port_range;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 设置 panic 钩子 - 捕获所有未处理的 panic
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("[PANIC] 发生未处理的错误: {}", panic_info);
        if let Some(location) = panic_info.location() {
            eprintln!("[PANIC] 错误位置: {}:{}", location.file(), location.line());
        }
        if let Some(payload) = panic_info.payload().downcast_ref::<&str>() {
            eprintln!("[PANIC] 错误详情: {}", payload);
        }
    }));
    
    // 初始化日志系统 - 确保所有级别的日志都能输出到控制台
    simple_logger::SimpleLogger::new()
        .with_level(log::LevelFilter::Trace) // 设置为最详细级别
        .with_colors(true) // 启用颜色输出
        .init()
        .unwrap_or_else(|e| {
            eprintln!("[ERROR] 初始化日志系统失败: {}", e);
        });
    
    // log::info!("应用程序启动中...");
    
    // 构建并运行 Tauri 应用
    if let Err(e) = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            list_ports,
            restart_winnet_service,
            release_port,
            get_dynamic_port_range,
            set_dynamic_port_range,
        ])
        .setup(|_app| {
            // log::info!("应用程序初始化完成");
            // let window = app.get_window("main").unwrap();
            Ok(())
        })
        .run(tauri::generate_context!()) 
    {
        log::error!("应用程序运行失败: {}", e);
        std::process::exit(1);
    }
    
    // log::info!("应用程序正常退出");
}