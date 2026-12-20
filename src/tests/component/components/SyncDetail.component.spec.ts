import { mount } from '@vue/test-utils';
import { expect, it } from 'vitest';
import SyncDetail from '@/components/SyncDetail.vue';
import { detail } from '@tests/fixtures/sync';
it('shows empty details then file changes, exclusions and conflict choices', async () => {
  const wrapper = mount(SyncDetail, { props: { detail, volumes: [], busy: false } });
  expect(wrapper.text()).toContain('Nessun conflitto');
  expect(wrapper.text()).toContain('Nessun percorso escluso');
  expect(wrapper.text()).toContain('Nessuna modifica recente');
  expect(wrapper.find('[data-testid="detail_trash_off"]').exists()).toBe(false);
  await wrapper.setProps({ detail: { ...detail, sync: { ...detail.sync, trashOff: true } } });
  expect(wrapper.get('[data-testid="detail_trash_off"]').text()).toContain(
    'rimossi definitivamente',
  );
  await wrapper.setProps({
    detail: {
      ...detail,
      sync: { ...detail.sync, paused: true, progress: null, error: 'full' },
      conflicts: [{ path: 'copy.txt', original: 'a.txt', size: 100 }],
      ignores: ['*.tmp'],
      changes: [
        { time: '2026-10-11T12:00:00Z', action: 'modified', path: 'a.txt' },
        { time: '2026-10-11T12:00:00Z', action: 'unknown', path: 'b.txt' },
      ],
    },
  });
  expect(wrapper.text()).toContain('*.tmp');
  const rows = wrapper.findAll('[data-testid="detail_changes"] tbody tr');
  expect(rows.map((row) => row.findAll('td')[0]?.text())).toEqual(['a.txt', 'b.txt']);
  expect(rows.map((row) => row.findAll('td')[1]?.text())).toEqual(['Modificato', 'unknown']);
  expect(wrapper.text()).toContain('full');
  await wrapper.get('[data-testid="keep_this_copy.txt"]').trigger('click');
  await wrapper.get('[data-testid="keep_other_copy.txt"]').trigger('click');
  expect(wrapper.emitted('resolve')).toEqual([
    ['copy.txt', 'this'],
    ['copy.txt', 'other'],
  ]);
  for (const action of ['close', 'pause', 'revoke']) {
    await wrapper.get(`[data-testid="detail_${action}"]`).trigger('click');
  }
  expect(wrapper.emitted('close')).toBeTruthy();
  expect(wrapper.emitted('pause')).toBeTruthy();
  expect(wrapper.emitted('revoke')).toBeTruthy();
  await wrapper.setProps({ detail: { ...detail, sync: { ...detail.sync, revoked: true } } });
  expect(wrapper.find('[data-testid="detail_revoke"]').exists()).toBe(false);
  await wrapper.get('[data-testid="detail_delete"]').trigger('click');
  expect(wrapper.emitted('delete')).toHaveLength(1);
  wrapper.unmount();
});

it('puts the folder the files leave from first', async () => {
  const route = () =>
    wrapper
      .findAll('[data-testid^="route_"]')
      .map((end) => end.text())
      .join(' | ');
  const wrapper = mount(SyncDetail, {
    props: { detail, volumes: [{ id: 'disk', name: 'Dati' }], busy: false },
  });
  expect(route()).toMatch(/Cartella sincronizzata.*\/home\/Foto \| .*\/Dati\/Foto/);
  await wrapper.setProps({ detail: { ...detail, sync: { ...detail.sync, mode: 'pc-to-nas' } } });
  expect(route()).toMatch(/Origine.*Portatile.* \| Destinazione.*NAS/);
  await wrapper.setProps({ detail: { ...detail, sync: { ...detail.sync, mode: 'nas-to-pc' } } });
  expect(route()).toMatch(/Origine.*NAS.* \| Destinazione.*Portatile/);
  wrapper.unmount();
});
