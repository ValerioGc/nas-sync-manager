import { mount } from '@vue/test-utils';
import { expect, it } from 'vitest';
import SyncList from '@/components/SyncList.vue';
import { listed } from '@tests/fixtures/sync';
it('shows computer, state and progress and emits the selected actions', async () => {
  const wrapper = mount(SyncList, {
    props: { syncs: [listed], busy: false },
  });
  expect(wrapper.text()).toContain('Portatile');
  expect(wrapper.text()).toContain('Mai');
  expect(wrapper.text()).not.toContain(listed.pcPath);
  expect(wrapper.find('progress').attributes('value')).toBe('50');
  for (const action of ['detail', 'pause', 'revoke']) {
    await wrapper.get(`[data-testid="${action}_${listed.id}"]`).trigger('click');
  }
  expect(wrapper.emitted('detail')?.[0]).toEqual([listed.id]);
  expect(wrapper.emitted('pause')?.[0]).toEqual([listed]);
  expect(wrapper.emitted('revoke')?.[0]).toEqual([listed.id]);
  await wrapper.setProps({
    syncs: [{ ...listed, paused: true, state: 'paused', progress: null, error: 'disk full' }],
  });
  expect(wrapper.get(`[data-testid="pause_${listed.id}"]`).attributes('title')).toBe('Riprendi');
  expect(wrapper.find('[aria-label="Riprendi Foto"]').exists()).toBe(true);
  expect(wrapper.text()).toContain('disk full');
  expect(wrapper.find('progress').exists()).toBe(false);
  await wrapper.setProps({ syncs: [{ ...listed, state: 'synced', progress: 100 }] });
  expect(wrapper.find('progress').exists()).toBe(false);
  await wrapper.setProps({ syncs: [{ ...listed, revoked: true }] });
  expect(wrapper.get(`[data-testid="pause_${listed.id}"]`).attributes('disabled')).toBeDefined();
  expect(wrapper.find(`[data-testid="revoke_${listed.id}"]`).exists()).toBe(false);
  await wrapper.get('[aria-label="Elimina Foto"]').trigger('click');
  expect(wrapper.emitted('delete')?.[0]).toEqual([listed.id]);
  await wrapper.setProps({ syncs: [] });
  expect(wrapper.text()).toContain('Nessuna sincronizzazione');
  wrapper.unmount();
});
