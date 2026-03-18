export interface AppSettings {
  general: GeneralSettings;
  scan: ScanSettings;
  clean: CleanSettings;
  storage: StorageSettings;
}

export interface GeneralSettings {
  language: string;
  autoStart: boolean;
  minimizeToTray: boolean;
  checkUpdates: boolean;
}

export interface ScanSettings {
  maxDepth: number;
  excludePaths: string[];
  followSymlinks: boolean;
  scanHidden: boolean;
}

export interface CleanSettings {
  defaultMode: string;
  moveToTrash: boolean;
  confirmBeforeClean: boolean;
  keepRecentDays: number;
}

export interface StorageSettings {
  configPath: string;
  historyPath: string;
  maxHistoryEntries: number;
}
