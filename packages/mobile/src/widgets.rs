//! The platform half of `ui::widgets` on Android (backlog 50.1): which widgets the launcher holds and
//! a redraw after the app rewrote their store, both on `MainActivity`; and the two entries
//! `WidgetCore` (packages/mobile/android-kotlin/CountedWidget.kt) calls from the widget process,
//! which run no `main()` and no Dioxus runtime, as `CountedPushService.reminderSentence` does.

#[cfg(target_os = "android")]
fn with_activity<T>(name: &str, call: impl FnOnce(&mut jni::JNIEnv, &jni::objects::JObject) -> jni::errors::Result<T>) -> Option<T> {
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
    match call(&mut env, &activity) {
        Ok(value) => Some(value),
        Err(e) => {
            let _ = env.exception_clear();
            tracing::warn!("counted: {name} unavailable: {e}");
            None
        }
    }
}

#[cfg(target_os = "android")]
fn placed() -> ui::widgets::Placed {
    with_activity("widgetIds", |env, activity| {
        let ids = jni::objects::JIntArray::from(env.call_method(activity, "widgetIds", "()[I", &[])?.l()?);
        let mut balance = vec![0; env.get_array_length(&ids)? as usize];
        env.get_int_array_region(&ids, 0, &mut balance)?;
        let list = env.call_method(activity, "hasListWidget", "()Z", &[])?.z()?;
        Ok(ui::widgets::Placed { balance, list })
    })
    .unwrap_or_default()
}

#[cfg(target_os = "android")]
fn reload() {
    with_activity("reloadWidgets", |env, activity| env.call_method(activity, "reloadWidgets", "()V", &[]).map(|_| ()));
}

#[cfg(target_os = "android")]
pub fn install() {
    ui::widgets::set_native(ui::widgets::NativeWidgets { placed: std::sync::Arc::new(placed), reload: std::sync::Arc::new(reload) });
}

#[cfg(target_os = "android")]
fn store_key(env: &jni::JNIEnv, key: &jni::objects::JByteArray) -> Option<[u8; 32]> {
    let mut bytes = env.convert_byte_array(key).ok()?;
    let key = <[u8; 32]>::try_from(bytes.as_slice()).ok();
    bytes.fill(0);
    key
}

#[cfg(target_os = "android")]
fn wipe(key: &mut Option<[u8; 32]>) {
    if let Some(key) = key.as_mut() {
        key.fill(0);
        std::hint::black_box(key);
    }
}

#[cfg(target_os = "android")]
fn answer(env: &mut jni::JNIEnv, json: Option<String>) -> jni::sys::jstring {
    match json.and_then(|s| env.new_string(s).ok()) {
        Some(s) => s.into_raw(),
        None => std::ptr::null_mut(),
    }
}

/// `WidgetCore.views`: each balance widget's view, as a JSON map keyed by widget id. An empty `key`
/// is a phone with no store key yet: every widget asks for its project.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_dioxus_main_WidgetCore_views<'l>(
    mut env: jni::JNIEnv<'l>,
    _class: jni::objects::JClass<'l>,
    dir: jni::objects::JString<'l>,
    key: jni::objects::JByteArray<'l>,
    ids: jni::objects::JIntArray<'l>,
    lang: jni::objects::JString<'l>,
    now: jni::sys::jlong,
    offset: jni::sys::jint,
) -> jni::sys::jstring {
    let json = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir: String = env.get_string(&dir).ok()?.into();
        let lang: String = env.get_string(&lang).ok()?.into();
        let mut widgets = vec![0; env.get_array_length(&ids).ok()? as usize];
        env.get_int_array_region(&ids, 0, &mut widgets).ok()?;
        let mut key = store_key(&env, &key);
        let json = ui::widgets::views_json(std::path::Path::new(&dir), key.as_ref(), &widgets, &lang, now, offset);
        wipe(&mut key);
        json
    }))
    .ok()
    .flatten();
    answer(&mut env, json)
}

/// `WidgetCore.list`: the "Mes projets" widget's rows, as JSON.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_dioxus_main_WidgetCore_list<'l>(
    mut env: jni::JNIEnv<'l>,
    _class: jni::objects::JClass<'l>,
    dir: jni::objects::JString<'l>,
    key: jni::objects::JByteArray<'l>,
    lang: jni::objects::JString<'l>,
    now: jni::sys::jlong,
    offset: jni::sys::jint,
) -> jni::sys::jstring {
    let json = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir: String = env.get_string(&dir).ok()?.into();
        let lang: String = env.get_string(&lang).ok()?.into();
        let mut key = store_key(&env, &key);
        let json = ui::widgets::list_json(std::path::Path::new(&dir), key.as_ref(), &lang, now, offset);
        wipe(&mut key);
        json
    }))
    .ok()
    .flatten();
    answer(&mut env, json)
}
