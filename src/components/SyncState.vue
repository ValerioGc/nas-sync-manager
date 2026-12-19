<script setup lang="ts">

import { useI18n } from '@/i18n';
import type { SyncState } from '@/types/sync';
import StateBadge from '@/components/StateBadge.vue';

interface Props {
  state: SyncState;
}

defineProps<Props>();

const { t } = useI18n();

const TONES: Record<SyncState, InstanceType<typeof StateBadge>['tone']> = {
  synced: 'success',
  syncing: 'info',
  scanning: 'info',
  paused: 'warning',
  offline: 'neutral',
  unknown: 'neutral',
  error: 'error',
  revoked: 'error',
};

</script>

<template>
  <StateBadge :tone="TONES[state]">{{ t.states[state] }}</StateBadge>
</template>
