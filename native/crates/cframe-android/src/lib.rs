use std::cell::RefCell;
use std::sync::{Mutex, OnceLock};

use jni::objects::{JClass, JObject};
use jni::sys::{jboolean, jfloat, jint, jstring, JNI_TRUE};
use jni::JNIEnv;
use ndk::native_window::NativeWindow;

use cframe_core::RobloxRuntime;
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
        Self { renderer: None, pending_window: None, width: 1, height: 1,
            status: "JNI ready; waiting for Android Surface".to_owned() }
    }
}

#[derive(Clone, Copy)]
enum EngineCommand {
    Move(f32, f32),
    Jump,
    Reset,
    Look(f32, f32),
}

static ENGINE: OnceLock<Mutex<EngineState>> = OnceLock::new();
static COMMANDS: OnceLock<Mutex<Vec<EngineCommand>>> = OnceLock::new();

thread_local! {
    // rook_dom has non-Send observer callbacks. Keep one runtime on the render thread;
    // JNI input threads send only plain numeric commands through COMMANDS.
    static RUNTIME: RefCell<Option<RobloxRuntime>> = RefCell::new(None);
}

fn engine() -> &'static Mutex<EngineState> {
    ENGINE.get_or_init(|| Mutex::new(EngineState::default()))
}

fn commands() -> &'static Mutex<Vec<EngineCommand>> {
    COMMANDS.get_or_init(|| Mutex::new(Vec::new()))
}

fn enqueue(command: EngineCommand) {
    if let Ok(mut queue) = commands().lock() { queue.push(command); }
}

fn set_java_string(env: &mut JNIEnv, value: String) -> jstring {
    env.new_string(value).expect("JNI string allocation failed").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_MainActivity_engineStatus(mut env: JNIEnv, _class: JClass) -> jstring {
    set_java_string(&mut env, format!("{} • JNI loaded", cframe_core::ENGINE_NAME))
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSurfaceCreated(
    mut env: JNIEnv, _this: JObject, surface: JObject, width: jint, height: jint,
) -> jstring {
    let window = unsafe { NativeWindow::from_surface(env.get_raw(), surface.as_raw()) };
    let result = match window {
        Some(window) => match engine().lock() {
            Ok(mut state) => {
                state.renderer = None;
                state.pending_window = Some(window);
                state.width = width.max(1) as u32;
                state.height = height.max(1) as u32;
                state.status = "ANativeWindow acquired; initializing wgpu".into();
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
    _env: JNIEnv, _this: JObject, width: jint, height: jint,
) {
    if let Ok(mut state) = engine().lock() {
        state.width = width.max(1) as u32;
        state.height = height.max(1) as u32;
        let (w, h) = (state.width, state.height);
        if let Some(renderer) = state.renderer.as_mut() { renderer.resize(w, h); }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeRenderFrame(_env: JNIEnv, _this: JObject) -> jboolean {
    let Ok(mut state) = engine().lock() else { return 0; };
    if state.renderer.is_none() {
        if let Some(window) = state.pending_window.take() {
            match GpuRenderer::new(window, state.width, state.height) {
                Ok(renderer) => { state.status = renderer.diagnostic(); state.renderer = Some(renderer); }
                Err(error) => { state.status = format!("GPU initialization error: {error}"); return 0; }
            }
        } else { return 0; }
    }

    let command_batch = match commands().lock() {
        Ok(mut queue) => queue.drain(..).collect::<Vec<_>>(),
        Err(_) => { state.status = "Input command queue lock failed".into(); return 0; }
    };
    let result = RUNTIME.with(|slot| {
        let mut runtime = slot.borrow_mut();
        if runtime.is_none() {
            *runtime = Some(RobloxRuntime::new().map_err(|e| format!("Rook runtime: {e}"))?);
        }
        let runtime = runtime.as_mut().expect("runtime was initialized");
        let Some(renderer) = state.renderer.as_mut() else { return Err("renderer was not initialized".to_owned()); };
        for command in command_batch {
            match command {
                EngineCommand::Move(x, z) => runtime.set_move_direction(x, z).map_err(|e| e.to_string())?,
                EngineCommand::Jump => { let _accepted = runtime.jump().map_err(|e| e.to_string())?; }
                EngineCommand::Reset => *runtime = RobloxRuntime::new().map_err(|e| e.to_string())?,
                EngineCommand::Look(dx, dy) => renderer.look(dx, dy),
            }
        }
        renderer.render_frame(runtime)
    });
    match result {
        Ok(()) => JNI_TRUE,
        Err(error) => { state.status = format!("Engine frame error: {error}"); 0 }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeRendererStatus(mut env: JNIEnv, _this: JObject) -> jstring {
    let status = engine().lock().map(|state| state.status.clone())
        .unwrap_or_else(|_| "ERROR: renderer state lock is poisoned".into());
    set_java_string(&mut env, status)
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSurfaceDestroyed(_env: JNIEnv, _this: JObject) {
    if let Ok(mut state) = engine().lock() {
        state.renderer = None;
        state.pending_window = None;
        state.status = "Surface released; GPU resources dropped".into();
    }
    if let Ok(mut queue) = commands().lock() { queue.clear(); }
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeSetMovement(_env: JNIEnv, _this: JObject, x: jfloat, z: jfloat) {
    enqueue(EngineCommand::Move(x, z));
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeJump(_env: JNIEnv, _this: JObject) {
    enqueue(EngineCommand::Jump);
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeReset(_env: JNIEnv, _this: JObject) {
    enqueue(EngineCommand::Reset);
}

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_EngineSurfaceView_nativeLook(_env: JNIEnv, _this: JObject, dx: jfloat, dy: jfloat) {
    enqueue(EngineCommand::Look(dx, dy));
}

#[cfg(test)]
mod tests {
    #[test]
    fn core_name_is_stable() { assert_eq!(cframe_core::ENGINE_NAME, "CFrame Engine"); }
}
