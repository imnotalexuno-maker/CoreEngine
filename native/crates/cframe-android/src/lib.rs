use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_cframe_engine_MainActivity_engineStatus(mut env: JNIEnv, _class: JClass) -> jstring {
    let value: JString = env.new_string("Rust core loaded through JNI").expect("JNI string allocation failed");
    value.into_raw()
}

#[cfg(test)]
mod tests { #[test] fn core_name_is_stable() { assert_eq!(cframe_core::ENGINE_NAME, "CFrame Engine"); } }
