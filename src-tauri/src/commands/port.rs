use std::process::Command;
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState};
use sysinfo::{Pid, System};
use serde::Serialize;

#[derive(Serialize)]
pub struct PortInfo {
    port: u16,                // 本地端口
    pid: Option<u32>,         // 进程ID
    process: Option<String>,  // 进程名
    protocol: String,         // 协议类型(TCP/UDP)
    local_address: String,    // 本地地址:端口
    remote_address: String,   // 远程地址:端口
    status: String,           // 连接状态
    direction: String,        // 连接方向(Inbound/Outbound)
}

#[tauri::command]
pub fn list_ports() -> Vec<PortInfo> {
    let af_flags: AddressFamilyFlags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto_flags = ProtocolFlags::TCP;
    let mut result = Vec::new();
    let system = System::new_all();

    if let Ok(sockets) = get_sockets_info(af_flags, proto_flags) {
        for info in sockets {
            if let ProtocolSocketInfo::Tcp(tcp) = info.protocol_socket_info {
                let pid = info.associated_pids.first().copied();
                let process = pid.and_then(|p| {
                    system.process(Pid::from(p as usize))
                        .map(|proc| proc.name().to_string())
                });
                // 确定连接方向
                let direction = if tcp.remote_addr.is_unspecified() || tcp.remote_port == 0 {
                    "LISTEN" // 监听端口
                } else {
                    "OUTBOUND" // 出站连接
                };

                // 将TcpState转换为可读的字符串
                let status = match tcp.state {
                    TcpState::Listen => "LISTEN",
                    TcpState::SynSent => "SYN_SENT",
                    TcpState::SynReceived => "SYN_RECEIVED",
                    TcpState::Established => "ESTABLISHED",
                    TcpState::FinWait1 => "FIN_WAIT_1",
                    TcpState::FinWait2 => "FIN_WAIT_2",
                    TcpState::CloseWait => "CLOSE_WAIT",
                    TcpState::Closing => "CLOSING",
                    TcpState::LastAck => "LAST_ACK",
                    TcpState::TimeWait => "TIME_WAIT",
                    TcpState::Closed => "CLOSED",
                    _ => "UNKNOWN",
                }.to_string();

                result.push(PortInfo {
                    port: tcp.local_port,
                    pid,
                    process,
                    protocol: "TCP".to_string(),
                    local_address: format!("{}:{}", tcp.local_addr, tcp.local_port),
                    status, // 添加状态信息
                    remote_address: format!("{}:{}", tcp.remote_addr, tcp.remote_port),
                    direction: direction.to_string(),
                });
            }
        }
    }

    result
}

#[tauri::command]
pub fn release_port(pid: u32) -> Result<(), String> {
    let mut system = System::new_all();
    system.refresh_processes();

    if let Some(process) = system.process(Pid::from(pid as usize)) {
        if process.kill() {
            Ok(())
        } else {
            Err(format!("Failed to kill process {}", pid))
        }
    } else {
        Err(format!("Process {} not found", pid))
    }
}

#[tauri::command]
pub async fn restart_winnet_service() -> String {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        // 使用单个 PowerShell 实例执行所有命令
        let script = r#"
            Start-Process -FilePath powershell -ArgumentList '-Command', `
                'Stop-Service -Name winnat -Force; Start-Service -Name winnat' `
                -Verb RunAs -WindowStyle Hidden -Wait
        "#;

        let mut cmd = Command::new("powershell");
        cmd.arg("-Command")
            .arg(script)
            .creation_flags(CREATE_NO_WINDOW);

        // 执行命令
        let output = cmd.output().expect("Failed to execute command");

        format!(
            "Output: {}",
            String::from_utf8_lossy(&output.stdout)
        )
    }

    #[cfg(not(target_os = "windows"))]
    {
        "This operation is only supported on Windows".to_string()
    }
}

#[tauri::command]
pub async fn get_dynamic_port_range() -> Result<(u16, u16), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let output = Command::new("netsh")
            .args(&["int", "ipv4", "show", "dynamicport", "tcp"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to execute command: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "Command failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let output_str = String::from_utf8_lossy(&output.stdout);
        
        // 解析输出，格式通常是："启动端口: 1024\n端口数: 64511"
        let start_port = output_str
            .lines()
            .find(|line| line.contains("启动端口") || line.contains("Start Port"))
            .and_then(|line| line.split(':').nth(1))
            .and_then(|s| s.trim().parse::<u16>().ok())
            .ok_or_else(|| "Failed to parse start port".to_string())?;

        let num_ports = output_str
            .lines()
            .find(|line| line.contains("端口数") || line.contains("Number of Ports"))
            .and_then(|line| line.split(':').nth(1))
            .and_then(|s| s.trim().parse::<u16>().ok())
            .ok_or_else(|| "Failed to parse number of ports".to_string())?;

        // 计算结束端口，自动限制在u16范围内
        let end_port = if num_ports == 0 {
            start_port // 如果端口数为0，结束端口等于起始端口
        } else {
            // 使用saturating_add避免溢出，然后取最小值65535
            start_port.saturating_add(num_ports - 1).min(65535)
        };
        Ok((start_port, end_port))
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("This operation is only supported on Windows".to_string())
    }
}

#[tauri::command]
pub async fn set_dynamic_port_range(start_port: u16, end_port: u16) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        // 计算端口数量
        let num_ports = end_port - start_port + 1;

        // 使用单个 PowerShell 实例执行所有命令
        let script = format!(
            "Start-Process -FilePath netsh -ArgumentList 'int', 'ipv4', 'set', 'dynamicport', 'tcp', 'start={}', 'num={}' -Verb RunAs -WindowStyle Hidden -Wait",
            start_port, num_ports
        );

        let mut cmd = Command::new("powershell");
        cmd.arg("-Command")
            .arg(script)
            .creation_flags(CREATE_NO_WINDOW);

        let output = cmd.output().map_err(|e| format!("Failed to execute command: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "Failed to set dynamic port range: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("This operation is only supported on Windows".to_string())
    }
}