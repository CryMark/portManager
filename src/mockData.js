export const mockPorts = [
  {
    id: 1,
    port: 8080,
    protocol: 'TCP',
    process: 'java.exe',
    pid: 5844,
    state: 'LISTEN',
    localAddr: '0.0.0.0',
    remoteAddr: '',
    upload: '1.2MB',
    download: '0KB',
    since: '2023-03-15 14:22'
  },
  {
    id: 2,
    port: 443,
    protocol: 'TCP',
    process: 'nginx',
    pid: 3021,
    state: 'ESTAB',
    localAddr: '127.0.0.1',
    remoteAddr: '192.168.1.15',
    upload: '5.1MB',
    download: '4.5MB',
    since: '2023-03-15 09:10'
  }
]

export const menuItems = [
  { icon: '🔄', name: '实时监控' },
  { icon: '🛡️', name: '防护策略' },
  { icon: '📊', name: '流量分析' },
  { 
    icon: '⚙️', 
    name: '高级工具',
    children: [
      { name: '端口转发' },
      { name: '占用历史' },
      { name: '冲突检测' }
    ]
  }
]