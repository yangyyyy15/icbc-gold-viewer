import { invoke } from '@tauri-apps/api/core';
import type { GoldDailyPoint, GoldTick } from '../types/gold';

export async function fetchGoldDaily(days = 30): Promise<GoldDailyPoint[]> {
  return await invoke<GoldDailyPoint[]>('get_gold_daily', { days });
}

export async function refreshGoldSnapshot(): Promise<GoldTick> {
  return await invoke<GoldTick>('refresh_gold_snapshot');
}