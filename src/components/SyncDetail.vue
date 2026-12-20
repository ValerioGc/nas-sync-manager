<script setup lang="ts">

import { useI18n } from '@/i18n';
import { formatBytes } from '@valeriogc/nas-base-app';
import { formatDate } from '@/services/sync';
import type { SyncDetail, Volume } from '@/types/sync';
import ChangeTable from '@/components/ChangeTable.vue';
import SyncRoute from '@/components/SyncRoute.vue';
import SyncState from '@/components/SyncState.vue';

import backIcon from '@/assets/icons/arrow-left.svg?url';
import deleteIcon from '@/assets/icons/delete.svg?url';
import pauseIcon from '@/assets/icons/pause.svg?url';
import playIcon from '@/assets/icons/play.svg?url';
import revokeIcon from '@/assets/icons/revoke.svg?url';

interface Props {
  detail: SyncDetail;
  volumes: Volume[];
  busy: boolean;
}

defineProps<Props>();

const emit = defineEmits<{
  close: [];
  pause: [];
  revoke: [];
  delete: [];
  resolve: [path: string, keep: 'this' | 'other'];
}>();

const { t, locale } = useI18n();

</script>

<template>
  <section class="sync_detail" data-testid="sync_detail">
    <header class="detail_header">
      <button
        type="button"
        class="app_button app_button--icon"
        :aria-label="t.close"
        :title="t.close"
        data-testid="detail_close"
        @click="emit('close')"
      >
        <img class="app_icon" :src="backIcon" alt="" aria-hidden="true" />
      </button>
      <h2 class="nas_selectable">{{ detail.sync.name }}</h2>
      <SyncState :state="detail.sync.state" />
      <div class="app_toolbar detail_actions">
        <button
          type="button"
          class="app_button"
          :disabled="busy || detail.sync.revoked"
          data-testid="detail_pause"
          @click="emit('pause')"
        >
          <img
            class="app_icon"
            :src="detail.sync.paused ? playIcon : pauseIcon"
            alt=""
            aria-hidden="true"
          />
          {{ detail.sync.paused ? t.resume : t.pause }}
        </button>
        <button
          v-if="detail.sync.revoked"
          type="button"
          class="app_button danger_button"
          :disabled="busy"
          data-testid="detail_delete"
          @click="emit('delete')"
        >
          <img class="app_icon" :src="deleteIcon" alt="" aria-hidden="true" />
          {{ t.deleteRecord }}
        </button>
        <button
          v-else
          type="button"
          class="app_button danger_button"
          :disabled="busy"
          data-testid="detail_revoke"
          @click="emit('revoke')"
        >
          <img class="app_icon" :src="revokeIcon" alt="" aria-hidden="true" />
          {{ t.revoke }}
        </button>
      </div>
    </header>

    <p v-if="detail.sync.error" class="app_error">{{ detail.sync.error }}</p>
    <p v-if="detail.sync.trashOff" class="trash_off" role="note" data-testid="detail_trash_off">
      {{ t.trashOff }}
    </p>

    <SyncRoute :sync="detail.sync" :volumes="volumes" />

    <dl class="detail_metrics">
      <div class="app_panel">
        <dt>{{ t.lastSync }}</dt>
        <dd>{{ formatDate(detail.sync.lastSync, locale, t.never) }}</dd>
      </div>
      <div class="app_panel">
        <dt>{{ t.files }}</dt>
        <dd>{{ detail.sync.globalFiles }}</dd>
      </div>
      <div class="app_panel">
        <dt>{{ t.space }}</dt>
        <dd>{{ formatBytes(detail.sync.globalBytes, locale) }}</dd>
      </div>
      <div class="app_panel">
        <dt>{{ t.remaining }}</dt>
        <dd>
          {{ detail.sync.needFiles }}
          <small>({{ formatBytes(detail.sync.needBytes, locale) }})</small>
        </dd>
      </div>
    </dl>
    <progress
      v-if="detail.sync.progress !== null && detail.sync.state !== 'synced'"
      :value="detail.sync.progress"
      max="100"
      :aria-label="t.progress"
    ></progress>

    <section class="app_panel detail_section" aria-labelledby="changes_title">
      <h3 id="changes_title">{{ t.changes }}</h3>
      <ChangeTable v-if="detail.changes.length" :changes="detail.changes" />
      <p v-else class="detail_empty">{{ t.noChanges }}</p>
    </section>

    <section class="app_panel detail_section" aria-labelledby="conflicts_title">
      <h3 id="conflicts_title">{{ t.conflicts }}</h3>
      <p v-if="!detail.conflicts.length" class="detail_empty">{{ t.noConflicts }}</p>
      <article v-for="conflict in detail.conflicts" :key="conflict.path" class="conflict_row">
        <dl>
          <dt>{{ t.original }}</dt>
          <dd class="nas_selectable">{{ conflict.original }}</dd>
          <dt>{{ t.conflictCopy }}</dt>
          <dd class="nas_selectable">
            {{ conflict.path }} ({{ formatBytes(conflict.size, locale) }})
          </dd>
        </dl>
        <div class="app_toolbar">
          <button
            type="button"
            class="app_button app_button--small"
            :disabled="busy || detail.sync.revoked"
            :data-testid="`keep_this_${conflict.path}`"
            @click="emit('resolve', conflict.path, 'this')"
          >
            {{ t.keepThis }}
          </button>
          <button
            type="button"
            class="app_button app_button--small"
            :disabled="busy || detail.sync.revoked"
            :data-testid="`keep_other_${conflict.path}`"
            @click="emit('resolve', conflict.path, 'other')"
          >
            {{ t.keepOther }}
          </button>
        </div>
      </article>
    </section>

    <section class="app_panel detail_section" aria-labelledby="ignores_title">
      <h3 id="ignores_title">{{ t.ignores }}</h3>
      <p v-if="!detail.ignores.length" class="detail_empty">{{ t.noIgnores }}</p>
      <ul v-else class="ignore_list">
        <li v-for="ignore in detail.ignores" :key="ignore">
          <code>{{ ignore }}</code>
        </li>
      </ul>
    </section>
  </section>
</template>

<style scoped lang="scss">

.sync_detail {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: $sync_space;
}

.detail_header {
  --app-icon-size: 18px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;

  h2 {
    margin: 0;
    font-size: 1.25rem;
    overflow-wrap: anywhere;
  }
}

.detail_actions {
  margin-left: auto;
}

.danger_button:hover:not(:disabled) {
  border-color: var(--tone-error);
  background: color-mix(in srgb, var(--tone-error) 14%, var(--nas-surface));
}

.detail_metrics {
  display: grid;
  grid-template-columns: minmax(0, 1.6fr) repeat(3, minmax(0, 1fr));
  gap: $sync_space;
  margin: 0;

  div {
    padding: 12px $sync_space;
  }

  dt {
    color: var(--nas-muted);
    font-size: 0.8125rem;
  }

  dd {
    margin: 2px 0 0;
    font-size: 1.0625rem;
    font-weight: 600;
  }

  small {
    color: var(--nas-muted);
    font-weight: 400;
  }
}

progress {
  width: 100%;
  accent-color: var(--nas-accent);
}

.trash_off {
  margin: 0;
  padding: $sync_space;
  border-left: 3px solid var(--tone-warning);
  border-radius: 6px;
  background: color-mix(in srgb, var(--tone-warning) 10%, transparent);
}

.detail_section {
  overflow: hidden;

  h3 {
    margin: 0;
    padding: 12px $sync_space;
    border-bottom: 1px solid var(--nas-outline);
    font-size: 1rem;
  }
}

.detail_empty {
  margin: 0;
  padding: $sync_space;
  color: var(--nas-muted);
}

.conflict_row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: $sync_space;
  padding: $sync_space;

  & + .conflict_row {
    border-top: 1px solid var(--nas-outline);
  }

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 4px $sync_space;
    margin: 0;
  }

  dt {
    color: var(--nas-muted);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
}

@media (max-width: 760px) {
  .detail_metrics {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.ignore_list {
  display: flex;
  flex-wrap: wrap;
  gap: $sync_space_small;
  margin: 0;
  padding: $sync_space;
  list-style: none;

  code {
    display: inline-block;
    padding: 3px 10px;
    border-radius: 6px;
    background: var(--nas-hover);
    overflow-wrap: anywhere;
  }
}

</style>
