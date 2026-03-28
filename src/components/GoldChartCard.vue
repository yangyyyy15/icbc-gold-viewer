<script setup lang="ts">
import { computed } from 'vue';

interface PointLike {
  label: string;
  value: number;
}

const props = defineProps<{
  title: string;
  subtitle?: string;
  points: PointLike[];
  height?: number;
}>();

const width = 980;
const height = computed(() => props.height ?? 320);
const paddingX = 32;
const paddingY = 28;

const minValue = computed(() => {
  if (!props.points.length) return 0;
  return Math.min(...props.points.map((p) => p.value));
});

const maxValue = computed(() => {
  if (!props.points.length) return 1;
  return Math.max(...props.points.map((p) => p.value));
});

const range = computed(() => Math.max(maxValue.value - minValue.value, 1));

const normalized = computed(() => {
  if (!props.points.length) return [];

  return props.points.map((p, index) => {
    const x =
      paddingX +
      (index * (width - paddingX * 2)) / Math.max(props.points.length - 1, 1);

    const y =
      height.value -
      paddingY -
      ((p.value - minValue.value) / range.value) * (height.value - paddingY * 2);

    return { ...p, x, y };
  });
});

const pathD = computed(() => {
  if (!normalized.value.length) return '';
  return normalized.value
    .map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x} ${p.y}`)
    .join(' ');
});

const areaD = computed(() => {
  if (!normalized.value.length) return '';
  const first = normalized.value[0];
  const last = normalized.value[normalized.value.length - 1];
  return `${pathD.value} L ${last.x} ${height.value - paddingY} L ${first.x} ${height.value - paddingY} Z`;
});

const yAxis = computed(() => {
  return Array.from({ length: 5 }, (_, i) => {
    const ratio = i / 4;
    const value = maxValue.value - (maxValue.value - minValue.value) * ratio;
    const y = paddingY + (height.value - paddingY * 2) * ratio;
    return { value, y };
  });
});
</script>

<template>
  <div class="chart-card">
    <div class="chart-head">
      <div>
        <h3>{{ title }}</h3>
        <p v-if="subtitle">{{ subtitle }}</p>
      </div>
      <div class="chart-range">
        <span>最低 {{ minValue.toFixed(2) }}</span>
        <span>最高 {{ maxValue.toFixed(2) }}</span>
      </div>
    </div>

    <div v-if="!points.length" class="chart-empty">暂无数据</div>

    <div v-else class="chart-wrap">
      <svg :viewBox="`0 0 ${width} ${height}`" class="chart-svg">
        <g>
          <line
            v-for="(tick, index) in yAxis"
            :key="index"
            :x1="paddingX"
            :x2="width - paddingX"
            :y1="tick.y"
            :y2="tick.y"
            class="grid-line"
          />
          <text
            v-for="(tick, index) in yAxis"
            :key="`label-${index}`"
            :x="8"
            :y="tick.y + 4"
            class="axis-text"
          >
            {{ tick.value.toFixed(2) }}
          </text>
        </g>

        <path :d="areaD" class="area-path" />
        <path :d="pathD" class="line-path" />

        <circle
          v-for="(p, index) in normalized"
          :key="index"
          :cx="p.x"
          :cy="p.y"
          r="4"
          class="point-dot"
        />
      </svg>
    </div>
  </div>
</template>

<style scoped>
.chart-card {
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.98), rgba(248, 250, 252, 0.95));
  border-radius: 24px;
  padding: 20px;
  box-shadow: 0 12px 36px rgba(15, 23, 42, 0.08);
  border: 1px solid rgba(226, 232, 240, 0.8);
}

.chart-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 12px;
}

.chart-head h3 {
  margin: 0;
  font-size: 20px;
  color: #0f172a;
}

.chart-head p {
  margin: 6px 0 0;
  color: #64748b;
  font-size: 13px;
}

.chart-range {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 12px;
  color: #64748b;
  text-align: right;
}

.chart-wrap {
  overflow-x: auto;
}

.chart-svg {
  width: 100%;
  display: block;
}

.grid-line {
  stroke: #e2e8f0;
  stroke-width: 1;
}

.axis-text {
  font-size: 11px;
  fill: #94a3b8;
}

.line-path {
  fill: none;
  stroke: #f59e0b;
  stroke-width: 3;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.area-path {
  fill: rgba(245, 158, 11, 0.12);
}

.point-dot {
  fill: #ffffff;
  stroke: #f59e0b;
  stroke-width: 2;
}

.chart-empty {
  padding: 64px 0;
  text-align: center;
  color: #94a3b8;
}
</style>