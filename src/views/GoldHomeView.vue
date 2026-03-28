<script setup lang="ts">
import { computed, onMounted } from 'vue';
import GoldChartCard from '../components/GoldChartCard.vue';
import GoldStatCard from '../components/GoldStatCard.vue';
import { useGoldStore } from '../stores/gold';

const store = useGoldStore();

onMounted(async () => {
  await store.loadAll(30);
});

const chartPoints = computed(() =>
  store.daily.map((d) => ({
    label: d.date,
    value: d.avg,
  })),
);

const latestDaily = computed(() => store.latestDaily);

const trendType = computed<'up' | 'down' | 'flat'>(() => {
  if (!latestDaily.value) return 'flat';
  if (latestDaily.value.change > 0) return 'up';
  if (latestDaily.value.change < 0) return 'down';
  return 'flat';
});
</script>

<template>
  <div class="page-shell">
    <div class="page-bg"></div>

    <main class="page-content">
      <section class="hero-card">
        <div class="hero-text">
          <div class="eyebrow">ICBC GOLD TRACKER</div>
          <h1>工商银行金价按天查看</h1>
          <p>
            展示最近 30 天人民币账户黄金价格走势，默认按天聚合，适合快速查看近期波动情况。
          </p>
        </div>

        <div class="hero-side">
          <div class="hero-badge">按天视图</div>
          <div class="hero-time" v-if="store.latest">最新抓取：{{ store.latest.timestamp }}</div>
        </div>
      </section>

      <div v-if="store.error" class="error-banner">
        {{ store.error }}
      </div>

      <section class="stats-grid">
        <GoldStatCard
          title="当前最新价"
          :value="store.latest ? store.latest.price.toFixed(2) : '--'"
          subtext="来自当前抓取结果"
        />

        <GoldStatCard
          title="最近一日均价"
          :value="latestDaily ? latestDaily.avg.toFixed(2) : '--'"
          subtext="按当日采样点平均"
        />

        <GoldStatCard
          title="最近一日涨跌"
          :value="latestDaily ? latestDaily.change.toFixed(2) : '--'"
          :trend="trendType"
          subtext="收盘 - 开盘"
        />

        <GoldStatCard
          title="最近一日涨跌幅"
          :value="latestDaily ? `${latestDaily.changeRate.toFixed(2)}%` : '--'"
          :trend="trendType"
          subtext="按日统计"
        />
      </section>

      <GoldChartCard
        title="近 30 天金价走势"
        subtitle="图中使用日均价展示每日波动"
        :points="chartPoints"
      />

      <section class="table-panel">
        <div class="table-header">
          <div>
            <h2>每日明细</h2>
            <p>包含开盘、收盘、最高、最低、均价和涨跌幅</p>
          </div>
          <button class="refresh-btn" @click="store.loadAll(30)" :disabled="store.loading">
            {{ store.loading ? '刷新中...' : '刷新数据' }}
          </button>
        </div>

        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>日期</th>
                <th>开盘</th>
                <th>收盘</th>
                <th>最高</th>
                <th>最低</th>
                <th>均价</th>
                <th>涨跌</th>
                <th>涨跌幅</th>
                <th>采样点数</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in store.daily" :key="item.date">
                <td class="date-cell">{{ item.date }}</td>
                <td>{{ item.open.toFixed(2) }}</td>
                <td>{{ item.close.toFixed(2) }}</td>
                <td>{{ item.high.toFixed(2) }}</td>
                <td>{{ item.low.toFixed(2) }}</td>
                <td>{{ item.avg.toFixed(2) }}</td>
                <td :class="item.change > 0 ? 'up' : item.change < 0 ? 'down' : 'flat'">
                  {{ item.change.toFixed(2) }}
                </td>
                <td :class="item.changeRate > 0 ? 'up' : item.changeRate < 0 ? 'down' : 'flat'">
                  {{ item.changeRate.toFixed(2) }}%
                </td>
                <td>{{ item.points }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
    </main>
  </div>
</template>

<style scoped>
.page-shell {
  min-height: 100vh;
  position: relative;
  overflow: hidden;
}

.page-bg {
  position: fixed;
  inset: 0;
  background:
    radial-gradient(circle at top left, rgba(251, 191, 36, 0.18), transparent 28%),
    radial-gradient(circle at top right, rgba(59, 130, 246, 0.12), transparent 22%),
    linear-gradient(180deg, #f8fafc 0%, #eef2ff 100%);
  z-index: 0;
}

.page-content {
  position: relative;
  z-index: 1;
  width: min(1280px, calc(100% - 32px));
  margin: 0 auto;
  padding: 28px 0 40px;
}

.hero-card {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 24px;
  padding: 28px;
  border-radius: 28px;
  background: linear-gradient(135deg, rgba(15, 23, 42, 0.96), rgba(30, 41, 59, 0.92));
  color: #fff;
  box-shadow: 0 18px 44px rgba(15, 23, 42, 0.18);
  margin-bottom: 22px;
}

.eyebrow {
  display: inline-block;
  font-size: 12px;
  letter-spacing: 0.18em;
  color: rgba(255, 255, 255, 0.65);
  margin-bottom: 12px;
}

.hero-text h1 {
  margin: 0 0 12px;
  font-size: 36px;
  line-height: 1.1;
}

.hero-text p {
  margin: 0;
  max-width: 760px;
  color: rgba(255, 255, 255, 0.78);
  line-height: 1.7;
}

.hero-side {
  min-width: 180px;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 10px;
}

.hero-badge {
  padding: 10px 14px;
  border-radius: 999px;
  background: rgba(251, 191, 36, 0.18);
  color: #fde68a;
  border: 1px solid rgba(251, 191, 36, 0.22);
  font-size: 13px;
}

.hero-time {
  font-size: 12px;
  color: rgba(255, 255, 255, 0.68);
}

.error-banner {
  padding: 14px 16px;
  margin-bottom: 18px;
  border-radius: 16px;
  background: #fff1f2;
  color: #be123c;
  border: 1px solid #fecdd3;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 16px;
  margin-bottom: 22px;
}

.table-panel {
  margin-top: 22px;
  border-radius: 24px;
  background: rgba(255, 255, 255, 0.92);
  border: 1px solid rgba(226, 232, 240, 0.85);
  box-shadow: 0 12px 36px rgba(15, 23, 42, 0.08);
  padding: 20px;
}

.table-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 16px;
}

.table-header h2 {
  margin: 0 0 6px;
  font-size: 22px;
  color: #0f172a;
}

.table-header p {
  margin: 0;
  color: #64748b;
  font-size: 13px;
}

.refresh-btn {
  border: none;
  border-radius: 14px;
  padding: 12px 16px;
  background: linear-gradient(135deg, #f59e0b, #f97316);
  color: white;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 0 10px 24px rgba(249, 115, 22, 0.2);
}

.refresh-btn:disabled {
  cursor: not-allowed;
  opacity: 0.7;
}

.table-wrap {
  overflow-x: auto;
}

table {
  width: 100%;
  border-collapse: collapse;
  min-width: 980px;
}

thead th {
  text-align: left;
  font-size: 13px;
  color: #64748b;
  font-weight: 700;
  background: #f8fafc;
  padding: 14px 12px;
  border-bottom: 1px solid #e2e8f0;
}

tbody td {
  padding: 14px 12px;
  border-bottom: 1px solid #eef2f7;
  color: #0f172a;
  font-size: 14px;
}

tbody tr:hover {
  background: rgba(248, 250, 252, 0.8);
}

.date-cell {
  font-weight: 700;
}

.up {
  color: #dc2626;
  font-weight: 700;
}

.down {
  color: #2563eb;
  font-weight: 700;
}

.flat {
  color: #334155;
  font-weight: 700;
}

@media (max-width: 1100px) {
  .stats-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .hero-card {
    flex-direction: column;
  }

  .hero-side {
    align-items: flex-start;
  }
}

@media (max-width: 720px) {
  .page-content {
    width: min(100% - 20px, 1280px);
    padding-top: 18px;
  }

  .hero-card {
    padding: 22px;
  }

  .hero-text h1 {
    font-size: 28px;
  }

  .stats-grid {
    grid-template-columns: 1fr;
  }
}
</style>