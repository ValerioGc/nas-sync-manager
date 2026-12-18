<script setup lang="ts">

import { useI18n } from '@/i18n';
import type { SyncState } from '@/types/sync';

interface Props {
  state: SyncState;
}

defineProps<Props>();

const { t } = useI18n();

const TONES: Record<SyncState, string> = {
  synced: 'tone_success',
  syncing: 'tone_info',
  scanning: 'tone_info',
  paused: 'tone_warning',
  offline: 'tone_neutral',
  unknown: 'tone_neutral',
  error: 'tone_error',
  revoked: 'tone_error',
};

</script>

<template>
  <span class="state_badge" :class="TONES[state]">{{ t.states[state] }}</span>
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
