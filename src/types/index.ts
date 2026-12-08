export interface FileEntry {
  name: string;
  path: string;
  size: number;
  modified: number;
  is_dir: boolean;
  is_hidden: boolean;
  is_symlink: boolean;
  extension: string;
}

export interface DriveInfo {
  name: string;
  path: string;
  display_name: string;
  icon: string | null;
}

export interface RecentFile {
  name: string;
  path: string;
  location: string;
  extension: string;
  size: number;
  accessed: number;
  is_dir: boolean;
}

export type SortKey = "name" | "size" | "modified" | "extension";
export type SortOrder = "asc" | "desc";

// フィルタチップ
export type FileTypeCategory = "folder" | "image" | "video" | "audio" | "document" | "archive";
export type SizeRange = "small" | "medium" | "large" | "huge";
export type ModifiedRange = "today" | "yesterday" | "thisWeek" | "thisMonth" | "thisYear" | "older";

export interface FilterState {
  types: FileTypeCategory[];
  sizeRange: SizeRange | null;
  modifiedRange: ModifiedRange | null;
}

// スマートフォルダ
export type SmartFolderConditionType =
  | "extension"
  | "name_contains"
  | "name_glob"
  | "size_min"
  | "size_max"
  | "modified_after"
  | "modified_before";

export interface SmartFolderCondition {
  type: SmartFolderConditionType;
  value: string;
}

export interface SmartFolder {
  id: number;
  name: string;
  conditions: SmartFolderCondition[];
  search_paths: string[];
  created_at: string;
}

/** 自動起動の状態 (Rust の AutostartState と対応) */
export type AutostartState = "enabled" | "disabled" | "disabledByUser" | "disabledByPolicy";
