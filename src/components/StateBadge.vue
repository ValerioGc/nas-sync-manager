<script setup lang="ts">

interface Props {
  tone: 'success' | 'info' | 'warning' | 'error' | 'neutral';
}

defineProps<Props>();

</script>

<template>
  <span class="state_badge" :class="`tone_${tone}`"><slot /></span>
</template>

<style scoped lang="scss">

.state_badge {
  --badge-tone: var(--nas-muted);
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 3px 10px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--badge-tone) 14%, transparent);
  color: var(--badge-tone);
  font-size: 0.8125rem;
  font-weight: 600;
  white-space: nowrap;

  &::before {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
    content: '';
  }
}

.tone_success {
  --badge-tone: var(--tone-success);
}

.tone_info {
  --badge-tone: var(--tone-info);
}

.tone_warning {
  --badge-tone: var(--tone-warning);
}

.tone_error {
  --badge-tone: var(--tone-error);
}

</style>
