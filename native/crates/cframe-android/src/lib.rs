use std::sync::{Mutex, OnceLock};

use jni::objects::{JClass, JObject};
use jni::sys::{jboolean, jfloat, jint, jstring, JNI_TRUE};
use jni::JNIEnv;
use ndk::native_window::NativeWindow;

use cframe_renderer::GpuRenderer;

struct EngineState {
    renderer: Option<GpuRenderer>,
    pending_window: Option<NativeWindow>,
    width: u32,
    height: u32,
    status: String,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            renderer: None,
            pending_window: None,
            width: 1,
            height: 1,
            status: "JNI ready; waiting for Android Surface".to_owned(),
        }
    }
}

static ENGINE: OnceLock<Mutex<EngineState>> = OnceLock::new();

fn engine() -> &'static Mutex<EngineState> {
    ENGINE.get_or_init(|| Mutex::new(EngineState::default()))
}

fn set_java_string(env: &mut JNIEnv, value: String) -> jstring {
    env.new_string(value)
        .expect("JNI string allocation failed")
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_MainActivity_engineStatus(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    set_java_string(&mut env, format!("{} • JNI loaded", cframe_core::ENGINE_NAME))
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSurfaceCreated(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    width: jint,
    height: jint,
) -> jstring {
    let window = unsafe { NativeWindow::from_surface(env.get_raw(), surface.as_raw()) };
    let result = match window {
        Some(window) => match engine().lock() {
            Ok(mut state) => {
                state.renderer = None;
                state.pending_window = Some(window);
                state.width = width.max(1) as u32;
                state.height = height.max(1) as u32;
                state.status = "ANativeWindow acquired; initializing wgpu on render thread".into();
                state.status.clone()
            }
            Err(_) => "ERROR: renderer state lock is poisoned".to_owned(),
        },
        None => "ERROR: ANativeWindow_fromSurface returned null".to_owned(),
    };
    set_java_string(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSurfaceChanged(
    _env: JNIEnv,
    _this: JObject,
    width: jint,
    height: jint,
) {
    if let Ok(mut state) = engine().lock() {
        state.width = width.max(1) as u32;
        state.height = height.max(1) as u32;
        let (width, height) = (state.width, state.height);
        if let Some(renderer) = state.renderer.as_mut() {
            renderer.resize(width, height);
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeRenderFrame(
    _env: JNIEnv,
    _this: JObject,
) -> jboolean {
    let Ok(mut state) = engine().lock() else {
        return 0;
    };
    if state.renderer.is_none() {
        if let Some(window) = state.pending_window.take() {
            match GpuRenderer::new(window, state.width, state.height) {
                Ok(renderer) => {
                    state.status = renderer.diagnostic();
                    state.renderer = Some(renderer);
                }
                Err(error) => {
                    state.status = format!("GPU initialization error: {error}");
                    return 0;
                }
            }
        } else {
            return 0;
        }
    }
    let render_result = state
        .renderer
        .as_mut()
        .map(GpuRenderer::render_frame)
        .unwrap_or_else(|| Err("renderer was not initialized".to_owned()));
    match render_result {
        Ok(()) => JNI_TRUE,
        Err(error) => {
            state.status = format!("GPU render error: {error}");
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeRendererStatus(
    mut env: JNIEnv,
    _this: JObject,
) -> jstring {
    let status = engine()
        .lock()
        .map(|state| state.status.clone())
        .unwrap_or_else(|_| "ERROR: renderer state lock is poisoned".into());
    set_java_string(&mut env, status)
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSurfaceDestroyed(
    _env: JNIEnv,
    _this: JObject,
) {
    if let Ok(mut state) = engine().lock() {
        state.renderer = None;
        state.pending_window = None;
        state.status = "Surface released; GPU resources dropped".into();
    }
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSetMovement(_env: JNIEnv, _this: JObject, x: jfloat, z: jfloat) {
    if let Ok(mut state) = engine().lock() {
        if let Some(renderer) = state.renderer.as_mut() {
            let result = renderer.set_move_direction(x, z);
            if let Err(error) = result { state.status = format!("Movement error: {error}"); }
        }
    }
}
#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeJump(_env: JNIEnv, _this: JObject) -> jboolean {
    let Ok(mut state) = engine().lock() else { return 0; };
    let result = state.renderer.as_mut().map(|renderer| renderer.jump())
        .unwrap_or_else(|| Err("renderer is not initialized".to_owned()));
    match result {
        Ok(true) => JNI_TRUE,
        Ok(false) => 0,
        Err(error) => { state.status = format!("Jump error: {error}"); 0 }
    }
}
#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeReset(_env: JNIEnv, _this: JObject) {
    if let Ok(mut state) = engine().lock() {
        if let Some(renderer) = state.renderer.as_mut() {
            let result = renderer.reset();
            if let Err(error) = result { state.status = format!("Reset error: {error}"); }
        }
    }
}
#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeLook(
    _env: JNIEnv, _this: JObject, dx: jfloat, dy: jfloat,
) {
    if let Ok(mut state) = engine().lock() {
        if let Some(renderer) = state.renderer.as_mut() { renderer.look(dx, dy); }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn core_name_is_stable() {
        assert_eq!(cframe_core::ENGINE_NAME, "CFrame Engine");
    }
}
