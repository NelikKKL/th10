// JS bridge imported by the wasm module as namespace `th10Platform`.
(function () {
  globalThis.th10Platform = {
    nowMs: () => performance.now(),
    log: (message) => {
      console.log('[th10]', message);
    },
    messageBox: (text, title) => {
      console.error(`[${title}] ${text}`);
      if (typeof alert === 'function') {
        alert(`${title}\n\n${text}`);
      }
    },
  };
})();
