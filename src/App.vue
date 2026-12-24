<script setup lang="ts">

import { computed, onMounted, onUnmounted, ref } from 'vue';
import { NasAppLayout, NasConfirmDialog, type NasCategory } from '@valeriogc/nas-base-app';
import { useNasLauncherContext } from '@/composables/useNasLauncherContext';
import { syncApi } from '@/services/sync';
import PageHeader from '@/components/PageHeader.vue';
import SectionContent from '@/components/SectionContent.vue';
import SettingsDialog from '@/components/SettingsDialog.vue';
import devicesIcon from '@/assets/icons/devices.svg?url';
import errorIcon from '@/assets/icons/error.svg?url';
import settingsIcon from '@/assets/icons/settings.svg?url';
import syncIcon from '@/assets/icons/sync.svg?url';
import type {
  Device,
  ListedSync,
  PendingAction,
  Section,
  Status,
  SyncDetail as Detail,
  Volume,
} from '@/types/sync';
const { t } = useNasLauncherContext();
const section = ref<Section>('syncs');
const syncs = ref<ListedSync[]>([]);
const devices = ref<Device[]>([]);
const volumes = ref<Volume[]>([]);
const status = ref<Status | null>(null);
const detail = ref<Detail | null>(null);
const selected = ref<string | null>(null);
const settingsOpen = ref(false);
const error = ref('');
const loading = ref(true);
const busy = ref(false);
const pending = ref<PendingAction | null>(null);
const confirmTitle = computed(() => {
  switch (pending.value?.kind) {
    case 'device':
      return t.value.revokeDeviceTitle;
    case 'record':
      return t.value.deleteRecordTitle;
    case 'conflict':
      return t.value.conflictTitle;
    default:
      return t.value.revokeSyncTitle;
  }
});

const confirmMessage = computed(() => {
  switch (pending.value?.kind) {
    case 'device':
      return t.value.revokeDeviceMessage;
    case 'record':
      return t.value.deleteRecordMessage;
    case 'conflict':
      return t.value.conflictMessage;
    default:
      return t.value.revokeSyncMessage;
  }
});

const confirmAction = computed(() => {
  if (pending.value?.kind === 'conflict') {
    return pending.value.keep === 'this' ? t.value.keepThis : t.value.keepOther;
  }
  return pending.value?.kind === 'record' ? t.value.deleteRecord : t.value.revoke;
});

const sections = computed<NasCategory<Section>[]>(() => [
  { value: 'syncs', label: t.value.sync, icon: syncIcon, testid: 'nav_syncs' },
  { value: 'devices', label: t.value.devices, icon: devicesIcon, testid: 'nav_devices' },
]);

const engine = computed(() => {
  const value = status.value;
  if (!value || value.running) {
    return null;
  }

  if (!value.installed) {
    return { tone: 'error', icon: errorIcon, ...t.value.engine.missing };
  }

  return value.failing
    ? { tone: 'error', icon: errorIcon, ...t.value.engine.failing }
    : { tone: 'info', icon: null, ...t.value.engine.starting };
});

let timer: ReturnType<typeof setInterval> | undefined;
let refreshing = false;
let alive = true;

async function refresh() {
  if (refreshing) {
    return;
  }

  refreshing = true;
  const id = selected.value;
  try {
    const [nextStatus, nextSyncs, nextDevices, nextVolumes, nextDetail] = await Promise.all([
      syncApi.status(),
      syncApi.syncs(),
      syncApi.devices(),
      syncApi.volumes(),
      id ? syncApi.detail(id) : Promise.resolve(null),
    ]);
    if (!alive) {
      return;
    }

    status.value = nextStatus;
    syncs.value = nextSyncs;
    devices.value = nextDevices;
    volumes.value = nextVolumes;
    if (id === selected.value) {
      detail.value = nextDetail;
    }
    error.value = '';
  } catch (error_) {
    if (alive) {
      error.value = String(error_);
    }
  } finally {
    refreshing = false;
    loading.value = false;
  }
}

function navigate(value: Section) {
  section.value = value;
  closeDetail();
}

function closeDetail() {
  selected.value = null;
  detail.value = null;
}

async function showDetail(id: string) {
  selected.value = id;
  detail.value = null;
  await refresh();
}

async function run(action: () => Promise<unknown>) {
  if (busy.value) {
    return;
  }

  busy.value = true;
  error.value = '';
  try {
    await action();
    pending.value = null;
    await refresh();
  } catch (error_) {
    error.value = String(error_);
  } finally {
    busy.value = false;
  }
}

async function pause(sync: ListedSync) {
  await run(() => syncApi.pause(sync.id, !sync.paused));
}

async function confirm() {
  const value = pending.value;
  if (!value) {
    return;
  }

  await run(async () => {
    if (value.kind === 'sync') {
      await syncApi.revoke(value.id);
    } else if (value.kind === 'record') {
      await syncApi.deleteRecord(value.id);
      closeDetail();
    } else if (value.kind === 'device') {
      await syncApi.revokeDevice(value.id);
      closeDetail();
    } else if (value.path && value.keep) {
      await syncApi.resolve(value.id, value.path, value.keep);
    }
  });
}

onMounted(() => {
  void refresh();
  timer = setInterval(() => {
    if (!document.hidden && !busy.value && !settingsOpen.value && !pending.value) {
      void refresh();
    }
  }, 5000);
});

onUnmounted(() => {
  alive = false;
  clearInterval(timer);
});

</script>

<template>
  <NasAppLayout
    :model-value="section"
    :categories="sections"
    :navigation-label="t.sectionsLabel"
    :content-attrs="{ class: 'sync_content' }"
    @update:model-value="navigate"
  >
    <template #icon="{ category }">
      <img class="app_icon category_icon" :src="category.icon" alt="" aria-hidden="true" />
    </template>

    <template #sidebar-footer>
      <hr class="sidebar_separator" />
      <button
        type="button"
        class="category_button settings_item"
        data-testid="nav_settings"
        @click="settingsOpen = true"
      >
        <img class="app_icon category_icon" :src="settingsIcon" alt="" aria-hidden="true" />
        {{ t.settings }}
      </button>
    </template>

    <PageHeader :section="section" :busy="busy" @refresh="refresh" />

    <div v-if="error" class="status_banner status_banner_error" role="alert">
      <img class="app_icon" :src="errorIcon" alt="" aria-hidden="true" />
      <span class="status_text">
        <strong>{{ t.loadFailed }}</strong>
        {{ error }}
      </span>
      <button
        type="button"
        class="app_button app_button--small"
        data-testid="retry"
        @click="refresh"
      >
        {{ t.retry }}
      </button>
    </div>
    <div
      v-if="engine"
      :class="['status_banner', { status_banner_error: engine.tone === 'error' }]"
      :role="engine.tone === 'error' ? 'alert' : 'status'"
      data-testid="engine_status"
    >
      <img v-if="engine.icon" class="app_icon" :src="engine.icon" alt="" aria-hidden="true" />
      <span v-else class="loading_spinner" aria-hidden="true"></span>
      <span class="status_text">
        <strong>{{ engine.title }}</strong>
        {{ engine.text }}
      </span>
    </div>

    <SectionContent
      :section="section"
      :loading="loading || Boolean(selected && !detail && !error)"
      :detail="detail"
      :syncs="syncs"
      :devices="devices"
      :volumes="volumes"
      :busy="busy"
      :device-id="status?.deviceId ?? null"
      @close="closeDetail"
      @detail="showDetail"
      @pause="pause"
      @request="(action) => (pending = action)"
    />

    <SettingsDialog v-if="settingsOpen" @close="settingsOpen = false" @saved="refresh" />

    <NasConfirmDialog
      v-if="pending"
      :title="confirmTitle"
      :message="confirmMessage"
      :cancel-label="t.cancel"
      :confirm-label="confirmAction"
      :busy="busy"
      cancel-testid="confirm_cancel"
      confirm-testid="confirm_action"
      @cancel="pending = null"
      @confirm="confirm"
    >
      <p v-if="error" class="app_error" role="alert">{{ error }}</p>
    </NasConfirmDialog>
  </NasAppLayout>
</template>

<style scoped lang="scss">

.sidebar_separator {
  width: 100%;
  margin: auto 0 0;
  border: 0;
  border-top: 1px solid var(--nas-border);
}

.settings_item {
  justify-content: center;
}

.status_banner {
  --app-icon-size: 18px;
  --status-tone: var(--tone-info);
  display: flex;
  align-items: flex-start;
  gap: $sync_space_small + 2px;
  margin-bottom: $sync_space;
  padding: 12px 14px;
  border: 1px solid color-mix(in srgb, var(--status-tone) 45%, transparent);
  border-radius: $sync_radius;
  background: color-mix(in srgb, var(--status-tone) 10%, var(--nas-surface));
  line-height: 1.45;

  .app_icon {
    margin-top: 2px;
  }

  // The spinner of the library, at the size of a line of the message.
  .loading_spinner {
    flex: none;
    width: 24px;
    border-width: 2px;
    border-top-color: var(--status-tone);
  }

  strong {
    display: block;
  }

  .app_button {
    margin-left: auto;
  }
}

.status_banner_error {
  --status-tone: var(--tone-error);
}

.status_text {
  min-width: 0;
  overflow-wrap: anywhere;
}

</style>
