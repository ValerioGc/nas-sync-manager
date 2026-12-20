<script setup lang="ts">

import { NasEmptyState } from '@valeriogc/nas-base-app';
import { useI18n } from '@/i18n';
import { formatDate } from '@/services/sync';
import type { Device } from '@/types/sync';
import StateBadge from '@/components/StateBadge.vue';

import devicesIcon from '@/assets/icons/devices.svg?url';
import revokeIcon from '@/assets/icons/revoke.svg?url';

interface Props {
  devices: Device[];
  busy: boolean;
}

defineProps<Props>();

const emit = defineEmits<{ revoke: [id: string] }>();

const { t, locale } = useI18n();

</script>

<template>
  <NasEmptyState
    v-if="!devices.length"
    class="nas_empty_framed"
    :title="t.emptyDevices"
    :description="t.emptyDevicesNote"
    data-testid="device_empty"
  >
    <template #icon>
      <span class="nas_empty_badge" aria-hidden="true">
        <img class="app_icon" :src="devicesIcon" alt="" />
      </span>
    </template>
  </NasEmptyState>

  <div v-else class="app_scroll">
    <table>
      <thead>
        <tr>
          <th scope="col">{{ t.computer }}</th>
          <th scope="col">{{ t.state }}</th>
          <th scope="col">{{ t.lastSeen }}</th>
          <th scope="col">{{ t.version }}</th>
          <th scope="col">{{ t.syncs }}</th>
          <th scope="col">{{ t.actions }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="device in devices" :key="device.id">
          <td class="device_computer">
            <strong class="nas_selectable">{{ device.name }}</strong>
            <small class="device_identity nas_selectable" :title="device.id">{{ device.id }}</small>
          </td>
          <td>
            <StateBadge :tone="device.online ? 'success' : 'neutral'">
              {{ device.online ? t.online : t.offline }}
            </StateBadge>
          </td>
          <td>{{ formatDate(device.lastSeen, locale, t.never) }}</td>
          <td>{{ device.clientVersion }}</td>
          <td>{{ device.syncs }}</td>
          <td>
            <button
              type="button"
              class="app_button app_button--icon device_revoke"
              :disabled="busy"
              :aria-label="`${t.revoke} ${device.name}`"
              :title="t.revoke"
              :data-testid="`device_revoke_${device.id}`"
              @click="emit('revoke', device.id)"
            >
              <img class="app_icon" :src="revokeIcon" alt="" aria-hidden="true" />
            </button>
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
  white-space: nowrap;
}

th {
  color: var(--nas-muted);
  font-size: 0.8125rem;
  font-weight: 600;
}

.device_computer {
  width: 100%;
  min-width: 160px;
}

// The identifier takes only the room the other columns leave.
.device_identity {
  display: block;
  width: 0;
  min-width: 100%;
  overflow: hidden;
  color: var(--nas-muted);
  text-overflow: ellipsis;
}

.device_revoke {
  --app-icon-size: 18px;
}

</style>
