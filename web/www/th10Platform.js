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
    // Present one RGBA frame from the software framebuffer into #game-canvas.
    presentFrame: (pixels, width, height) => {
      if (!pixels || !width || !height) return;
      let canvas = document.getElementById('game-canvas');
      if (!canvas) {
        canvas = document.createElement('canvas');
        canvas.id = 'game-canvas';
        canvas.width = width;
        canvas.height = height;
        const host = document.getElementById('game-stage') || document.body;
        if (host) host.appendChild(canvas);
      }
      if (canvas.width !== width) canvas.width = width;
      if (canvas.height !== height) canvas.height = height;
      const context = canvas.getContext('2d');
      if (!context) return;
      if (pixels.length !== width * height * 4) return;
      const data = new Uint8ClampedArray(pixels);
      context.putImageData(new ImageData(data, width, height), 0, 0);
    },
  };
})();
