export interface ScheduleTask {
  id: string;
  name: string;
  scene: string;
  mode: string;
  cron: string;
  enabled: boolean;
  lastRun: string | null;
  nextRun: string | null;
  lastResult: string | null;
  cleanedSize: number;
}

export interface SchedulerStats {
  totalTasks: number;
  activeTasks: number;
  totalCleaned: number;
  lastRunTime: string | null;
}
