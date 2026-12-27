// WebGL2 backend of the D3D9 emulation. init() returns false to keep the CPU
// renderer with the 2D canvas (no WebGL2, or ?canvas in the address).
(() => {
  const VS = `#version 300 es
layout(location=0) in vec4 aClip; layout(location=1) in vec4 aScr; layout(location=2) in vec2 aUv;
layout(location=3) in vec4 aCol; layout(location=4) in float aFog;
uniform vec2 uSize, uZ; uniform vec4 uVp; uniform bool uXform;
out vec2 vUv; out vec4 vCol; out float vFog;
void main() {
  if (uXform) {
    float w = aClip.w;
    gl_Position = vec4((uVp.x/uSize.x*2.0-1.0)*w + (aClip.x+w)*uVp.z/uSize.x,
      (uVp.y/uSize.y*2.0-1.0)*w + (w-aClip.y)*uVp.w/uSize.y,
      (2.0*uZ.x-1.0)*w + 2.0*(uZ.y-uZ.x)*aClip.z, w);
  } else {
    float w = aScr.w > 0.0 ? 1.0/aScr.w : 1.0;
    gl_Position = vec4(vec3(aScr.xy/uSize*2.0-1.0, aScr.z*2.0-1.0)*w, w);
  }
  // D3D9 samples pixels at integer coordinates, GL at +0.5.
  gl_Position.xy += gl_Position.w / uSize;
  vUv = aUv; vCol = aCol/255.0; vFog = aFog; gl_PointSize = 1.0;
}`;
  const FS = `#version 300 es
precision highp float; precision highp int;
in vec2 vUv; in vec4 vCol; in float vFog;
uniform sampler2D uTex; uniform ivec3 uColor, uAlpha; uniform vec4 uTf; uniform vec3 uFogColor;
uniform bool uFog; uniform int uAtest; uniform float uRef;
out vec4 o;
vec4 arg(int a, vec4 t) {
  int s = a & 15; vec4 v = s == 2 ? t : s == 3 ? uTf : vCol;
  if ((a & 16) != 0) v = 1.0 - v;
  if ((a & 96) != 0) v = v.aaaa;
  return v;
}
vec4 op(int k, vec4 a, vec4 b, vec4 t) {
  if (k == 2) return a; if (k == 3) return b;
  if (k >= 4 && k <= 6) return a*b*float(1 << (k-4));
  if (k == 7) return a+b; if (k == 8) return a+b-0.5; if (k == 9) return (a+b-0.5)*2.0;
  if (k == 10) return a-b; if (k == 11) return a+b-a*b;
  if (k >= 12 && k <= 16) {
    float f = (k == 13 || k == 15) ? t.a : k == 14 ? uTf.a : vCol.a;
    return k == 15 ? a + b*(1.0-f) : mix(b, a, f);
  }
  return vCol;
}
void main() {
  vec4 t = texture(uTex, vUv);
  vec4 c = clamp(vec4(op(uColor.x, arg(uColor.y,t), arg(uColor.z,t), t).rgb,
                      op(uAlpha.x, arg(uAlpha.y,t), arg(uAlpha.z,t), t).a), 0.0, 1.0);
  if (uFog) c.rgb = mix(uFogColor, c.rgb, clamp(vFog, 0.0, 1.0));
  float a = floor(c.a*255.0 + 0.5);
  bool ok = uAtest == 8 || (uAtest == 2 && a < uRef) || (uAtest == 3 && a == uRef) ||
    (uAtest == 4 && a <= uRef) || (uAtest == 5 && a > uRef) || (uAtest == 6 && a != uRef) ||
    (uAtest == 7 && a >= uRef);
  if (!ok) discard;
  o = c;
}`;
  let gl, fbo, color, depth, white, W, H;
  const u = {};
  const textures = new Map();
  const rgb = (c) => [(c >>> 16 & 255) / 255, (c >>> 8 & 255) / 255, (c & 255) / 255];

  function makeTexture(w, h, data) {
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    return t;
  }

  function setup(canvas) {
    gl = canvas.getContext('webgl2', { alpha: false, antialias: false });
    if (!gl) throw new Error('no webgl2');
    const program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]]) {
      const shader = gl.createShader(type);
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader));
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program));
    gl.useProgram(program);
    for (const n of ['uSize', 'uZ', 'uVp', 'uXform', 'uColor', 'uAlpha', 'uTf', 'uFogColor', 'uFog', 'uAtest', 'uRef']) {
      u[n] = gl.getUniformLocation(program, n);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    // Matches the 15-float DrawVert on the Rust side.
    [[4, 0], [4, 16], [2, 32], [4, 40], [1, 56]].forEach(([size, offset], i) => {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, size, gl.FLOAT, false, 60, offset);
    });
    white = makeTexture(1, 1, new Uint8Array([255, 255, 255, 255]));
  }

  globalThis.th10Gpu = {
    init(width, height) {
      if (new URLSearchParams(location.search).has('canvas')) return false;
      const canvas = document.getElementById('game-canvas');
      try {
        if (!gl) setup(canvas);
        W = canvas.width = width;
        H = canvas.height = height;
        gl.deleteFramebuffer(fbo); gl.deleteTexture(color); gl.deleteRenderbuffer(depth);
        color = makeTexture(W, H, null);
        depth = gl.createRenderbuffer();
        gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
        gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, W, H);
        fbo = gl.createFramebuffer();
        gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, color, 0);
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
        return true;
      } catch (error) {
        console.warn('[th10] WebGL2 недоступен, рисую через canvas', error);
        gl = null;
        // A canvas that already has a WebGL context cannot give a 2D one.
        canvas.replaceWith(canvas.cloneNode());
        return false;
      }
    },
    clear(flags, c, z, [x0, y0, x1, y1]) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(x0, y0, x1 - x0, y1 - y0);
      gl.colorMask(true, true, true, true);
      gl.depthMask(true);
      gl.clearColor((c & 255) / 255, (c >>> 8 & 255) / 255, (c >>> 16 & 255) / 255, (c >>> 24) / 255);
      gl.clearDepth(z);
      gl.clear((flags & 1 ? gl.COLOR_BUFFER_BIT : 0) | (flags & 2 ? gl.DEPTH_BUFFER_BIT : 0));
    },
    draw(verts, s, view) {
      const [prim, zen, zwrite, zfunc, blend, src, dst, bop, separate, srcA, dstA, bopA, cull,
        atest, afunc, aref, mask, fog, fogColor, tf, cop, c1, c2, aop, a1, a2,
        tex, addrU, addrV, linear, x0, y0, x1, y1, xform, hasAlpha] = s;
      const F = [gl.ONE, gl.ZERO, gl.ONE, gl.SRC_COLOR, gl.ONE_MINUS_SRC_COLOR, gl.SRC_ALPHA,
        gl.ONE_MINUS_SRC_ALPHA, gl.DST_ALPHA, gl.ONE_MINUS_DST_ALPHA, gl.DST_COLOR,
        gl.ONE_MINUS_DST_COLOR, gl.SRC_ALPHA_SATURATE, gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA,
        gl.CONSTANT_ALPHA, gl.ONE_MINUS_CONSTANT_ALPHA];
      const E = [gl.FUNC_ADD, gl.FUNC_ADD, gl.FUNC_SUBTRACT, gl.FUNC_REVERSE_SUBTRACT, gl.MIN, gl.MAX];
      const WRAP = [gl.REPEAT, gl.REPEAT, gl.MIRRORED_REPEAT, gl.CLAMP_TO_EDGE, gl.CLAMP_TO_EDGE, gl.MIRRORED_REPEAT];
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.viewport(0, 0, W, H);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(x0, y0, Math.max(x1 - x0, 0), Math.max(y1 - y0, 0));
      if (blend) gl.enable(gl.BLEND); else gl.disable(gl.BLEND);
      gl.blendFuncSeparate(F[src], F[dst], F[separate ? srcA : src], F[separate ? dstA : dst]);
      gl.blendEquationSeparate(E[bop], E[separate ? bopA : bop]);
      gl.blendColor(0, 0, 0, (tf >>> 24) / 255);
      gl.colorMask(!!(mask & 1), !!(mask & 2), !!(mask & 4), !!(mask & 8) && !!hasAlpha);
      if (zen) gl.enable(gl.DEPTH_TEST); else gl.disable(gl.DEPTH_TEST);
      gl.depthFunc(gl.NEVER + (zfunc >= 1 && zfunc <= 8 ? zfunc - 1 : 7));
      gl.depthMask(!!zwrite);
      // Rows are stored top-down, so D3D clockwise is GL front-facing here.
      if (cull === 2 || cull === 3) {
        gl.enable(gl.CULL_FACE);
        gl.cullFace(cull === 2 ? gl.FRONT : gl.BACK);
      } else gl.disable(gl.CULL_FACE);
      gl.bindTexture(gl.TEXTURE_2D, textures.get(tex) || white);
      const filter = linear ? gl.LINEAR : gl.NEAREST;
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, WRAP[addrU] || gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, WRAP[addrV] || gl.REPEAT);
      gl.uniform2f(u.uSize, W, H);
      gl.uniform4f(u.uVp, view[0], view[1], view[2], view[3]);
      gl.uniform2f(u.uZ, view[4], view[5]);
      gl.uniform1i(u.uXform, xform);
      gl.uniform3i(u.uColor, cop, c1, c2);
      gl.uniform3i(u.uAlpha, aop, a1, a2);
      gl.uniform4f(u.uTf, ...rgb(tf), (tf >>> 24) / 255);
      gl.uniform3f(u.uFogColor, ...rgb(fogColor));
      gl.uniform1i(u.uFog, fog ? 1 : 0);
      gl.uniform1i(u.uAtest, atest ? afunc : 8);
      gl.uniform1f(u.uRef, aref & 255);
      gl.bufferData(gl.ARRAY_BUFFER, verts, gl.STREAM_DRAW);
      // D3D primitive types 1..6 mapped to GL modes.
      gl.drawArrays([0, gl.POINTS, gl.LINES, gl.LINE_STRIP, gl.TRIANGLES, gl.TRIANGLE_STRIP, gl.TRIANGLE_FAN][prim], 0, verts.length / 15);
    },
    texture(id, width, height, data) {
      gl.deleteTexture(textures.get(id) || null);
      textures.set(id, makeTexture(width, height, data));
    },
    free(id) {
      if (!gl) return;
      gl.deleteTexture(textures.get(id) || null);
      textures.delete(id);
    },
    read(pixels) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.readPixels(0, 0, W, H, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    },
    write(pixels) {
      gl.bindTexture(gl.TEXTURE_2D, color);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, W, H, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    },
    present() {
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, fbo);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
      gl.disable(gl.SCISSOR_TEST);
      gl.blitFramebuffer(0, 0, W, H, 0, H, W, 0, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    },
  };
})();
