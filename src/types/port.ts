export interface PortInfo {
  port: number
  pid: number | null
  process: string | null
  protocol: string
  local_address: string
}
