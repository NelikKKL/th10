// JS bridge imported by the wasm module as namespace `th10Platform`.
(function () {
  // -------------------------------------------------------------------------
  // Text rasterization bridge for TextRenderer.rs (GDI TextOutA emulation).
  //
  // The Rust side keeps TH10's GDI pipeline (CreateDIBSection + TextOutA +
  // InvertAlpha). TextOutA calls `rasterizeText` with the raw CP932 bytes of
  // the string and of the font face; we decode them, draw the text with an
  // offscreen 2D canvas using an MS Gothic-like fixed-pitch fallback stack,
  // and return the 8-bit alpha coverage mask (width * height, row-major).
  // -------------------------------------------------------------------------
  const TEXT_RASTER_CACHE_LIMIT = 512;
  const TEXT_RASTER_CACHE_BYTES = 16 * 1024 * 1024;
  const textRasterCache = new Map();
  let textRasterCacheBytes = 0;
  let textRasterCanvas = null;
  let textRasterContext = null;
  let cp932Decoder = null;
  let cp932DecoderFailed = false;

  function decodeCp932(bytes) {
    if (typeof bytes === 'string') return bytes;
    if (!bytes || bytes.length === 0) return '';
    if (!cp932DecoderFailed) {
      try {
        if (!cp932Decoder) cp932Decoder = new TextDecoder('shift_jis');
        return cp932Decoder.decode(bytes);
      } catch (error) {
        cp932DecoderFailed = true;
      }
    }
    // TextDecoder('shift_jis') unavailable: ASCII-only fallback.
    let text = '';
    for (let i = 0; i < bytes.length; i += 1) {
      const byte = bytes[i];
      text += byte < 0x80 ? String.fromCharCode(byte) : '?';
    }
    return text;
  }

  function textRasterCachePut(key, mask) {
    const existing = textRasterCache.get(key);
    if (existing) {
      textRasterCacheBytes -= existing.length;
      textRasterCache.delete(key);
    }
    textRasterCache.set(key, mask);
    textRasterCacheBytes += mask.length;
    while (
      textRasterCache.size > TEXT_RASTER_CACHE_LIMIT ||
      textRasterCacheBytes > TEXT_RASTER_CACHE_BYTES
    ) {
      const oldestKey = textRasterCache.keys().next().value;
      if (oldestKey === undefined) break;
      const oldest = textRasterCache.get(oldestKey);
      textRasterCache.delete(oldestKey);
      textRasterCacheBytes -= oldest.length;
    }
  }

  function rasterizeText(text, pixelHeight, face, maxWidth, maxHeight) {
    const width = maxWidth | 0;
    const height = maxHeight | 0;
    const px = pixelHeight | 0;
    if (width <= 0 || height <= 0) return new Uint8Array(0);
    const bytes = text instanceof Uint8Array ? text : new Uint8Array(text || []);
    const faceBytes = face instanceof Uint8Array ? face : new Uint8Array(face || []);
    const decodedText = decodeCp932(bytes);
    const decodedFace = decodeCp932(faceBytes).replace(/["\\]/g, '').trim();
    const cacheKey =
      px + '|' + width + 'x' + height + '|' + decodedFace + '|' + decodedText;
    const cached = textRasterCache.get(cacheKey);
    if (cached) {
      // Refresh recency in the Map (insertion-ordered).
      textRasterCache.delete(cacheKey);
      textRasterCache.set(cacheKey, cached);
      return cached;
    }
    const mask = new Uint8Array(width * height);
    if (decodedText.length === 0 || px <= 0) {
      textRasterCachePut(cacheKey, mask);
      return mask;
    }
    if (!textRasterCanvas) {
      if (typeof document === 'undefined') {
        textRasterCachePut(cacheKey, mask);
        return mask;
      }
      textRasterCanvas = document.createElement('canvas');
      textRasterContext = textRasterCanvas.getContext('2d', {
        willReadFrequently: true,
      });
    }
    const canvas = textRasterCanvas;
    const context = textRasterContext;
    if (!context) {
      textRasterCachePut(cacheKey, mask);
      return mask;
    }
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    context.clearRect(0, 0, width, height);
    const families = [];
    if (decodedFace) families.push('"' + decodedFace + '"');
    families.push(
      '"MS Gothic"',
      '"ＭＳ ゴシック"',
      '"Noto Sans CJK JP"',
      '"Yu Gothic"',
      'sans-serif'
    );
    context.font = px + 'px ' + families.join(', ');
    context.textBaseline = 'top';
    context.textAlign = 'left';
    context.fillStyle = '#ffffff';
    let cursorX = 0;
    for (const glyph of decodedText) {
      if (cursorX >= width) break;
      if (glyph === '\n' || glyph === '\r') continue;
      let advance = context.measureText(glyph).width;
      if (!(advance > 0)) advance = px * 0.5;
      if (glyph !== ' ' && glyph !== '\u3000') {
        context.fillText(glyph, Math.round(cursorX), 0);
      }
      cursorX += advance;
    }
    const image = context.getImageData(0, 0, width, height).data;
    for (let i = 0, j = 3; i < mask.length; i += 1, j += 4) {
      mask[i] = image[j];
    }
    textRasterCachePut(cacheKey, mask);
    return mask;
  }

  const streamFiles = new Map();

  globalThis.th10Platform = {
    nowMs: () => performance.now(),
    // Large read-only files (thbgm.dat) live as JS byte views; the Rust side
    // reads them synchronously in small chunks through readFileChunk.
    registerStreamFile: (name, bytes) => {
      streamFiles.set(name, bytes);
      return bytes.length;
    },
    readFileChunk: (name, offset, buffer) => {
      const data = streamFiles.get(name);
      if (!data) return 0;
      const start = offset >>> 0;
      if (start >= data.length) return 0;
      const count = Math.min(buffer.length, data.length - start);
      buffer.set(data.subarray(start, start + count));
      return count;
    },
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
      // A view over wasm memory: no 1.2 MB copy every frame.
      const data = new Uint8ClampedArray(pixels.buffer, pixels.byteOffset, pixels.length);
      context.putImageData(new ImageData(data, width, height), 0, 0);
    },
    // Rasterize CP932 text into an 8-bit alpha coverage mask (maxWidth *
    // maxHeight bytes, row-major). Called from TextRenderer.rs::TextOutA.
    rasterizeText,
  };
})();
