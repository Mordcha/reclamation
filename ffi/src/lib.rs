//! JNI bridge for the Android system-WebView shell.
//!
//! The shell calls these functions. They are not a framework: four entry
//! points that open the core, pass one JSON message, and read photo or tile
//! bytes.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use jni::objects::{JClass, JString};
use jni::sys::{jbyteArray, jint, jstring};
use jni::JNIEnv;
use reclamation_core::{Core, OpenOptions, SystemClock, MAX_SKEW_MS};

static CORE: Mutex<Option<Core>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Core>> {
    CORE.lock().unwrap_or_else(|err| err.into_inner())
}

fn jstring_to_rust(env: &mut JNIEnv, value: &JString) -> Result<String, String> {
    env.get_string(value)
        .map(|s| s.into())
        .map_err(|err| err.to_string())
}

fn return_jstring(env: &mut JNIEnv, text: String) -> jstring {
    env.new_string(text)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

fn json_error(err: &str) -> String {
    let escaped = err.replace('\\', "\\\\").replace('"', "\\\"");
    format!(r#"{{"ok":false,"error":"{escaped}"}}"#)
}

fn bytes_or_null(env: &mut JNIEnv, bytes: Option<Vec<u8>>) -> jbyteArray {
    let Some(bytes) = bytes else {
        return std::ptr::null_mut();
    };
    let Ok(array) = env.new_byte_array(bytes.len() as i32) else {
        return std::ptr::null_mut();
    };
    let signed = unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const i8, bytes.len()) };
    if env.set_byte_array_region(&array, 0, signed).is_err() {
        return std::ptr::null_mut();
    }
    array.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_app_reclamation_spike_Core_nativeOpen<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    dir: JString<'local>,
    device: JString<'local>,
    map_path: JString<'local>,
) -> jstring {
    let outcome = (|| {
        let dir = jstring_to_rust(&mut env, &dir)?;
        let device = jstring_to_rust(&mut env, &device)?;
        let map_path = jstring_to_rust(&mut env, &map_path)?;
        let map_path = if map_path.is_empty() {
            None
        } else {
            Some(PathBuf::from(map_path))
        };
        let core = Core::open_with(OpenOptions {
            dir: PathBuf::from(dir),
            device_id: device,
            clock: Arc::new(SystemClock),
            map_path,
            max_skew_ms: MAX_SKEW_MS,
        })
        .map_err(|err| err.to_string())?;
        let mut guard = lock();
        *guard = Some(core);
        let ping = guard
            .as_mut()
            .ok_or("core missing after open")?
            .handle_json(r#"{"id":1,"method":"ping"}"#);
        Ok::<String, String>(ping)
    })();
    let text = match outcome {
        Ok(ping) => ping,
        Err(err) => json_error(&err),
    };
    return_jstring(&mut env, text)
}

#[no_mangle]
pub extern "system" fn Java_app_reclamation_spike_Core_nativeCall<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    request: JString<'local>,
) -> jstring {
    let outcome = (|| {
        let request = jstring_to_rust(&mut env, &request)?;
        let mut guard = lock();
        let core = guard.as_mut().ok_or("core is not open")?;
        Ok::<String, String>(core.handle_json(&request))
    })();
    let text = match outcome {
        Ok(text) => text,
        Err(err) => json_error(&err),
    };
    return_jstring(&mut env, text)
}

#[no_mangle]
pub extern "system" fn Java_app_reclamation_spike_Core_nativeThumb<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    sha: JString<'local>,
    which: jint,
) -> jbyteArray {
    let outcome = (|| {
        let sha = jstring_to_rust(&mut env, &sha)?;
        let guard = lock();
        let core = guard.as_ref().ok_or("core is not open")?;
        let bytes = if which == 0 {
            core.read_photo(&sha)
        } else {
            core.read_thumb(&sha)
        };
        bytes.map_err(|err| err.to_string())
    })();
    match outcome {
        Ok(bytes) => bytes_or_null(&mut env, Some(bytes)),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_app_reclamation_spike_Core_nativeTile<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    z: jint,
    x: jint,
    y: jint,
) -> jbyteArray {
    if z < 0 || x < 0 || y < 0 {
        return std::ptr::null_mut();
    }
    let bytes = {
        let guard = lock();
        let Some(core) = guard.as_ref() else {
            return std::ptr::null_mut();
        };
        core.tile_bytes(z as u32, x as u32, y as u32).ok().flatten()
    };
    bytes_or_null(&mut env, bytes)
}

/// Read a JPEG from disk and store it. Called off the Android UI thread.
/// Large camera photos are shrunk inside `save_photo`.
#[no_mangle]
pub extern "system" fn Java_app_reclamation_spike_Core_nativeSavePhotoFile<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    path: JString<'local>,
    project_eid: JString<'local>,
    caption: JString<'local>,
) -> jstring {
    let outcome = (|| {
        let path = jstring_to_rust(&mut env, &path)?;
        let project_eid = jstring_to_rust(&mut env, &project_eid)?;
        let caption = jstring_to_rust(&mut env, &caption)?;
        let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
        let mut guard = lock();
        let core = guard.as_mut().ok_or("core is not open")?;
        let saved = core
            .save_photo(&project_eid, &bytes, Some(caption), None)
            .map_err(|err| err.to_string())?;
        Ok::<String, String>(format!(
            r#"{{"ok":true,"eid":"{}","sha256":"{}","bytes":{}}}"#,
            saved.eid, saved.sha256, saved.bytes
        ))
    })();
    let text = match outcome {
        Ok(text) => text,
        Err(err) => json_error(&err),
    };
    return_jstring(&mut env, text)
}
