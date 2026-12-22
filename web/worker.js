// This separate Wasm instance keeps synchronous negamax off the UI thread.
const version = self.location.search;
const ready = import(`./schess_web.js${version}`).then(async module => {
  await module.default({ module_or_path: `./schess_web_bg.wasm${version}` });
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
