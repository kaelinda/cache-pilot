export type CleanMode = "safe" | "balanced" | "deep";

export type ScanPhase = "idle" | "scanning" | "scan_complete" | "cleaning" | "clean_complete";

export interface ScanRule {
  id: string;
  name: string;
  description: string;
  path: string;
  size: number;
  fileCount: number;
  safetyLevel: CleanMode;
  checked: boolean;
}

export interface RuleGroup {
  id: string;
  name: string;
  icon: string;
  description: string;
  rules: ScanRule[];
  totalSize: number;
  totalFiles: number;
}

export interface ScanProgress {
  phase: string;
  currentPath: string;
  scannedItems: number;
  totalSize: number;
  progress: number;
  groupsFound: number;
}

export interface ScanResult {
  groups: RuleGroup[];
  totalSize: number;
  totalFiles: number;
  scanDuration: number;
}
