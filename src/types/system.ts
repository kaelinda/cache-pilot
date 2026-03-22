export interface CpuInfo {
  usage: number;
  name: string;
  cores: number;
  frequency: number;
}

export interface MemoryInfo {
  total: number;
  used: number;
  available: number;
  usagePercent: number;
}

export interface DiskInfo {
  name: string;
  mountPoint: string;
  total: number;
  used: number;
  available: number;
  usagePercent: number;
  fileSystem: string;
}

export interface NetworkInfo {
  interface: string;
  received: number;
  transmitted: number;
}

export interface NetworkSpeed {
  download: number;
  upload: number;
}

export interface SystemInfo {
  hostname: string;
  osName: string;
  osVersion: string;
  kernelVersion: string;
  uptime: number;
  cpu: CpuInfo;
  memory: MemoryInfo;
  disks: DiskInfo[];
  networks: NetworkInfo[];
  networkSpeed: NetworkSpeed;
}
