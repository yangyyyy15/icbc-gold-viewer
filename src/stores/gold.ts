import { defineStore } from 'pinia';
import { fetchGoldDaily, refreshGoldSnapshot } from '../api/gold';
import type { GoldDailyPoint, GoldTick } from '../types/gold';

interface GoldState {
  daily: GoldDailyPoint[];
  latest: GoldTick | null;
  loading: boolean;
  error: string | null;
}

export const useGoldStore = defineStore('gold', {
  state: (): GoldState => ({
    daily: [],
    latest: null,
    loading: false,
    error: null,
  }),

  getters: {
    latestDaily(state): GoldDailyPoint | null {
      if (!state.daily.length) return null;
      return state.daily[state.daily.length - 1] ?? null;
    },
  },

  actions: {
    async loadAll(days = 30) {
      this.loading = true;
      this.error = null;

      let snapshotError: string | null = null;
      let dailyError: string | null = null;

      try {
        this.latest = await refreshGoldSnapshot();
      } catch (err) {
        snapshotError = err instanceof Error ? err.message : '最新价加载失败';
        this.latest = null;
      }

      try {
        this.daily = await fetchGoldDaily(days);
      } catch (err) {
        dailyError = err instanceof Error ? err.message : '日线数据加载失败';
        this.daily = [];
      }

      if (snapshotError && dailyError) {
        this.error = `最新价和日线数据都加载失败：${snapshotError}；${dailyError}`;
      } else if (snapshotError) {
        this.error = `最新价加载失败：${snapshotError}`;
      } else if (dailyError) {
        this.error = `日线数据加载失败：${dailyError}`;
      }

      this.loading = false;
    },
  },
});