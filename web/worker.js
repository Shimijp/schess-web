// This separate Wasm instance keeps synchronous negamax off the UI thread.
const ready = import('./schess_web.js').then(async module => {
  await module.default();
  return module.search;
});
self.onmessage = async ({data}) => {
  try {
    const search = await ready;
    self.postMessage(search(data) ?? '');
  } catch (error) {
    console.error(error);
    self.postMessage('');
  }
};
