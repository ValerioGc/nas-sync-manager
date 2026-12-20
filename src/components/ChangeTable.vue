<script setup lang="ts">

import { useI18n } from '@/i18n';
import { formatDate } from '@/services/sync';
import type { Change } from '@/types/sync';

interface Props {
  changes: Change[];
}

defineProps<Props>();

const { t, locale } = useI18n();

const TONES: Record<string, string> = {
  added: 'change_added',
  modified: 'change_modified',
  deleted: 'change_deleted',
};

const label = (action: string) =>
  t.value.changeActions[action as keyof typeof t.value.changeActions] ?? action;

</script>

<template>
  <div class="app_scroll">
    <table data-testid="detail_changes">
      <thead>
        <tr>
          <th scope="col">{{ t.file }}</th>
          <th scope="col">{{ t.operation }}</th>
          <th scope="col">{{ t.date }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(change, index) in changes" :key="`${change.time}-${index}`">
          <td class="change_path nas_selectable">{{ change.path }}</td>
          <td :class="TONES[change.action]">{{ label(change.action) }}</td>
          <td class="change_time">{{ formatDate(change.time, locale) }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped lang="scss">

th,
td {
  padding: 10px $sync_space;
}

th {
  color: var(--nas-muted);
  font-size: 0.8125rem;
  font-weight: 600;
}

tbody tr:last-child td {
  border-bottom: 0;
}

.change_path {
  min-width: 140px;
  overflow-wrap: anywhere;
}

.change_added {
  color: var(--tone-success);
}

.change_modified {
  color: var(--tone-info);
}

.change_deleted {
  color: var(--tone-error);
}

.change_time {
  color: var(--nas-muted);
  white-space: nowrap;
}

</style>
