import { mount } from '@vue/test-utils';
import { expect, it } from 'vitest';
import SyncState from '@/components/SyncState.vue';

it.each([
  ['synced', 'tone_success'],
  ['syncing', 'tone_info'],
  ['paused', 'tone_warning'],
  ['offline', 'tone_neutral'],
  ['error', 'tone_error'],
] as const)('gives the state %s the class %s', (state, tone) => {
  const wrapper = mount(SyncState, { props: { state } });
  expect(wrapper.classes()).toContain(tone);
  expect(wrapper.text()).not.toBe('');
  wrapper.unmount();
});
