<script setup lang="ts">

import { computed } from 'vue';
import { useI18n } from '@/i18n';
import { diskPath } from '@/services/sync';
import type { ListedSync, Volume } from '@/types/sync';

import arrowIcon from '@/assets/icons/arrow-right.svg?url';
import devicesIcon from '@/assets/icons/devices.svg?url';
import folderIcon from '@/assets/icons/folder.svg?url';
import syncIcon from '@/assets/icons/sync.svg?url';

interface Props {
  sync: ListedSync;
  volumes: Volume[];
}

const props = defineProps<Props>();

const { t } = useI18n();

const ends = computed(() => {
  const computer = {
    key: 'computer',
    icon: devicesIcon,
    place: props.sync.deviceName,
    path: props.sync.pcPath,
  };
  const nas = {
    key: 'nas',
    icon: folderIcon,
    place: 'NAS',
    path: diskPath(props.sync.nasPath, props.volumes),
  };
  return props.sync.mode === 'nas-to-pc' ? [nas, computer] : [computer, nas];
});

const twoWay = computed(() => props.sync.mode === 'two-way');

const role = (index: number) => {
  if (twoWay.value) {
    return t.value.syncedFolder;
  }
  return index === 0 ? t.value.origin : t.value.destination;
};

</script>

<template>
  <div class="sync_route" data-testid="detail_route">
    <template v-for="(end, index) in ends" :key="end.key">
      <div v-if="index" class="route_mode">
        <img
          class="app_icon"
          :class="{ route_arrow: !twoWay }"
          :src="twoWay ? syncIcon : arrowIcon"
          alt=""
          aria-hidden="true"
        />
        <span>{{ t.modes[sync.mode] }}</span>
      </div>
      <div class="app_panel route_end" :data-testid="`route_${end.key}`">
        <img class="app_icon" :src="end.icon" alt="" aria-hidden="true" />
        <div class="route_text">
          <span class="route_role">{{ role(index) }}</span>
          <strong>{{ end.place }}</strong>
          <code>{{ end.path }}</code>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped lang="scss">

.sync_route {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
  align-items: center;
  gap: $sync_space;
}

.route_end {
  --app-icon-size: 22px;
  display: flex;
  align-items: center;
  gap: $sync_space;
  height: 100%;
  padding: $sync_space;
}

.route_text {
  display: grid;
  gap: 2px;
  min-width: 0;

  code {
    color: var(--nas-muted);
    overflow-wrap: anywhere;
  }
}

.route_role {
  color: var(--nas-muted);
  font-size: 0.8125rem;
}

.route_mode {
  --app-icon-size: 22px;
  display: grid;
  justify-items: center;
  gap: 4px;
  color: var(--nas-muted);
  font-size: 0.8125rem;
  text-align: center;
}

@media (max-width: 760px) {
  .sync_route {
    grid-template-columns: minmax(0, 1fr);
  }

  .route_arrow {
    transform: rotate(90deg);
  }
}

</style>
