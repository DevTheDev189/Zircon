import { onActivated, onMounted, ref } from 'vue';

/**
 * Re-triggers `.z-card-stagger` CSS animations on both initial mount and
 * subsequent `<KeepAlive>` activations without unmounting or resetting state.
 */
export function usePageStagger() {
  const staggerActive = ref(true);

  const retrigger = () => {
    staggerActive.value = false;
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        staggerActive.value = true;
      });
    });
  };

  onMounted(() => {
    staggerActive.value = true;
  });

  onActivated(retrigger);

  return { staggerActive };
}
