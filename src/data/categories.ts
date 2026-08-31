import { invoke } from '@tauri-apps/api/core';

export interface CategoryL2 {
  name: string;
  isDefault: boolean;
  /** 图标(emoji,可为空字符串) */
  icon: string;
}

export interface CategoryGroup {
  l1: string;
  l2: CategoryL2[];
}

// 分类数据从数据库读取（可在「分类管理」页自定义;默认分类受保护;支出/收入各自独立一套）
export async function fetchCategories(kind: 'expense' | 'income'): Promise<CategoryGroup[]> {
  return invoke<CategoryGroup[]>('get_categories', { kind });
}

export function level1List(groups: CategoryGroup[]): string[] {
  return groups.map((g) => g.l1);
}

export function getLevel2Categories(groups: CategoryGroup[], l1: string): string[] {
  const g = groups.find((x) => x.l1 === l1);
  return g ? g.l2.map((item) => item.name) : [];
}

export function getLevel2Items(groups: CategoryGroup[], l1: string): CategoryL2[] {
  const g = groups.find((x) => x.l1 === l1);
  return g ? g.l2 : [];
}
