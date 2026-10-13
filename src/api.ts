import { invoke } from "@tauri-apps/api/core";
import type { Overview, PortableTool, Stats, ToolInput } from "./types";

/** 一次性取回工具列表与统计（只做一次磁盘检查），启动/刷新主入口 */
export const loadOverview = () => invoke<Overview>("load_overview");

export const listTools = () => invoke<PortableTool[]>("list_tools");

export const addTool = (input: ToolInput) =>
  invoke<PortableTool>("add_tool", { input });

export const updateTool = (id: string, input: ToolInput) =>
  invoke<PortableTool>("update_tool", { id, input });

export const deleteTool = (id: string) => invoke<void>("delete_tool", { id });

export const toggleFavorite = (id: string) =>
  invoke<PortableTool>("toggle_favorite", { id });

export const launchTool = (id: string) =>
  invoke<PortableTool>("launch_tool", { id });

export const revealTool = (id: string) => invoke<void>("reveal_tool", { id });

export const getStats = () => invoke<Stats>("get_stats");

export const exportData = (path: string) =>
  invoke<number>("export_data", { path });

export const importData = (path: string) =>
  invoke<number>("import_data", { path });

export const dataFilePath = () => invoke<string>("data_file_path");
