<script setup lang="ts">
defineProps<{
  title: string;
  value: string;
  subtext?: string;
  trend?: 'up' | 'down' | 'flat';
}>();
</script>

<template>
  <div class="stat-card">
    <div class="stat-title">{{ title }}</div>
    <div class="stat-value" :class="trend ?? 'flat'">{{ value }}</div>
    <div v-if="subtext" class="stat-subtext">{{ subtext }}</div>
  </div>
</template>

<style scoped>
.stat-card {
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.96), rgba(255, 255, 255, 0.82));
  border: 1px solid rgba(255, 255, 255, 0.6);
  border-radius: 20px;
  padding: 18px;
  box-shadow: 0 10px 30px rgba(15, 23, 42, 0.08);
  backdrop-filter: blur(10px);
}

.stat-title {
  font-size: 13px;
  color: #64748b;
  margin-bottom: 10px;
}

.stat-value {
  font-size: 28px;
  line-height: 1.1;
  font-weight: 800;
  color: #0f172a;
}

.stat-value.up {
  color: #dc2626;
}

.stat-value.down {
  color: #2563eb;
}

.stat-value.flat {
  color: #0f172a;
}

.stat-subtext {
  margin-top: 8px;
  font-size: 12px;
  color: #94a3b8;
}
</style>