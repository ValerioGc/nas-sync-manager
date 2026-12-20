<script setup lang="ts">

import { NasEmptyState } from '@valeriogc/nas-base-app';
import { useI18n } from '@/i18n';
import { formatDate } from '@/services/sync';
import type { ListedSync } from '@/types/sync';
import SyncState from '@/components/SyncState.vue';

import deleteIcon from '@/assets/icons/delete.svg?url';
import infoIcon from '@/assets/icons/info.svg?url';
import pauseIcon from '@/assets/icons/pause.svg?url';
import playIcon from '@/assets/icons/play.svg?url';
import revokeIcon from '@/assets/icons/revoke.svg?url';
import syncIcon from '@/assets/icons/sync.svg?url';

interface Props {
  syncs: ListedSync[];
  busy: boolean;
}

defineProps<Props>();

const emit = defineEmits<{
  detail: [id: string];
  pause: [sync: ListedSync];
  revoke: [id: string];
  delete: [id: string];
}>();

const { t, locale } = useI18n();

</script>

<template>
  <NasEmptyState
    v-if="!syncs.length"
    class="nas_empty_framed"
    :title="t.emptySyncs"
    :description="t.emptySyncsNote"
    data-testid="sync_empty"
  >
    <template #icon>
      <span class="nas_empty_badge" aria-hidden="true">
        <img class="app_icon" :src="syncIcon" alt="" />
      </span>
    </template>
  </NasEmptyState>

  <div v-else class="app_scroll">
    <table>
      <thead>
        <tr>
          <th scope="col">{{ t.name }}</th>
          <th scope="col">{{ t.computer }}</th>
          <th scope="col">{{ t.state }}</th>
          <th scope="col">{{ t.lastSync }}</th>
          <th scope="col">{{ t.actions }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="sync in syncs" :key="sync.id" :data-testid="`sync_${sync.id}`">
          <td>
            <strong class="nas_selectable">{{ sync.name }}</strong>
            <small class="sync_mode">{{ t.modes[sync.mode] }}</small>
          </td>
          <td>{{ sync.deviceName }}</td>
          <td>
            <SyncState :state="sync.state" />
            <progress
              v-if="sync.progress !== null && sync.state !== 'synced'"
              :value="sync.progress"
              max="100"
              :aria-label="t.progress"
            ></progress>
            <span v-if="sync.error" class="app_error sync_error">{{ sync.error }}</span>
          </td>
          <td class="sync_time">{{ formatDate(sync.lastSync, locale, t.never) }}</td>
          <td>
            <div class="row_actions">
              <button
                type="button"
                class="app_button app_button--icon"
                :aria-label="`${t.details} ${sync.name}`"
                :title="t.details"
                :data-testid="`detail_${sync.id}`"
                @click="emit('detail', sync.id)"
              >
                <img class="app_icon" :src="infoIcon" alt="" aria-hidden="true" />
              </button>
              <button
                type="button"
                class="app_button app_button--icon"
                :disabled="busy || sync.revoked"
                :aria-label="`${sync.paused ? t.resume : t.pause} ${sync.name}`"
                :title="sync.paused ? t.resume : t.pause"
                :data-testid="`pause_${sync.id}`"
                @click="emit('pause', sync)"
              >
                <img
                  class="app_icon"
                  :src="sync.paused ? playIcon : pauseIcon"
                  alt=""
                  aria-hidden="true"
                />
              </button>
              <button
                v-if="sync.revoked"
                type="button"
                class="app_button app_button--icon"
                :disabled="busy"
                :aria-label="`${t.deleteRecord} ${sync.name}`"
                :title="t.deleteRecord"
                :data-testid="`delete_${sync.id}`"
                @click="emit('delete', sync.id)"
              >
                <img class="app_icon" :src="deleteIcon" alt="" aria-hidden="true" />
              </button>
              <button
                v-else
                type="button"
                class="app_button app_button--icon"
                :disabled="busy"
                :aria-label="`${t.revoke} ${sync.name}`"
                :title="t.revoke"
                :data-testid="`revoke_${sync.id}`"
                @click="emit('revoke', sync.id)"
              >
                <img class="app_icon" :src="revokeIcon" alt="" aria-hidden="true" />
              </button>
            </div>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped lang="scss">

th,
td {
  padding: 12px $sync_space;
  vertical-align: middle;
}

th {
  color: var(--nas-muted);
  font-size: 0.8125rem;
  font-weight: 600;
  white-space: nowrap;
}

.sync_mode {
  display: block;
  color: var(--nas-muted);
}

.sync_error {
  display: block;
  overflow-wrap: anywhere;
}

.sync_time {
  white-space: nowrap;
}

.row_actions {
  --app-icon-size: 18px;
  display: flex;
  gap: $sync_space_small;
}

progress {
  display: block;
  width: 100%;
  max-width: 160px;
  margin-top: 6px;
  accent-color: var(--nas-accent);
}

</style>
