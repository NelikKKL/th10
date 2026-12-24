// Port of ScriptViewerNullableDelete.cpp.
//
// Original standalone body 0x0040A430..0x0040A441 uses a private ESI
// ScriptViewerView* and releases it through the real destructor/free route.

use crate::ScriptViewer::ScriptViewerView;

pub unsafe fn ScriptViewerNullableDelete(viewer: *mut ScriptViewerView) {
    if !viewer.is_null() {
        drop(Box::from_raw(viewer));
    }
}
