export interface PortableTool {
  id: string;
  name: string;
  exePath: string;
  icon: string;
  category: string;
  version: string;
  description: string;
  sizeMb: number;
  tags: string[];
  favorite: boolean;
  runAsAdmin: boolean;
  createdAt: number;
  updatedAt: number;
  lastLaunchedAt: number | null;
  launchCount: number;
  exists: boolean;
}

export interface ToolInput {
  name: string;
  exePath: string;
  icon: string;
  category: string;
  version: string;
  description: string;
  tags: string[];
  favorite: boolean;
  runAsAdmin: boolean;
}

export interface CategoryStat {
  category: string;
  count: number;
  sizeMb: number;
  launches: number;
}

export interface Stats {
  totalTools: number;
  totalLaunches: number;
  favoriteCount: number;
  totalSizeMb: number;
  missingCount: number;
  categoryStats: CategoryStat[];
  topTools: PortableTool[];
  recentTools: PortableTool[];
}

export interface Overview {
  tools: PortableTool[];
  stats: Stats;
}

export type ToastType = "success" | "error" | "info";

export interface ToastItem {
  id: number;
  type: ToastType;
  text: string;
}
