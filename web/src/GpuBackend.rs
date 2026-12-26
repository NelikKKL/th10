// Bridge to www/th10Gpu.js (WebGL2). Native builds stay on the CPU rasterizer.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn init(width: u32, height: u32) -> bool;
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn clear(flags: u32, color: u32, z: f32, rect: &[i32]);
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn draw(verts: &[f32], state: &[u32], view: &[f32]);
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn texture(id: u32, width: u32, height: u32, rgba: &[u8]);
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn free(id: u32);
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn read(pixels: &mut [u8]);
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn write(pixels: &[u8]);
    #[wasm_bindgen(js_namespace = th10Gpu)]
    pub fn present();
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    pub fn init(_: u32, _: u32) -> bool { false }
    pub fn clear(_: u32, _: u32, _: f32, _: &[i32]) {}
    pub fn draw(_: &[f32], _: &[u32], _: &[f32]) {}
    pub fn texture(_: u32, _: u32, _: u32, _: &[u8]) {}
    pub fn free(_: u32) {}
    pub fn read(_: &mut [u8]) {}
    pub fn write(_: &[u8]) {}
    pub fn present() {}
}
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;
