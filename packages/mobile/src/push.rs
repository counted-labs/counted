//! The two platform halves of `ui::common::push`: ask the OS for permission and a device token,
//! and get that token into `COUNTED_DATA_DIR/push_token`. See docs/plans/push-notifications.md.

/// Calls `MainActivity.requestPush(vapid, prompt)` (packages/mobile/android-kotlin/MainActivity.kt),
/// which prompts for POST_NOTIFICATIONS when `prompt` and registers with the UnifiedPush distributor under our VAPID
/// key; `CountedPushService` writes the resulting subscription to the file. A `dx serve` build has
/// no such method: the call raises NoSuchMethodError, which is cleared here so it cannot surface as
/// a crash on the next JNI call.
#[cfg(target_os = "android")]
pub fn request_push(prompt: bool) {
    let inner = |env: &mut jni::JNIEnv| -> jni::errors::Result<()> {
        let ctx = ndk_context::android_context();
        let activity = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
        let vapid = env.new_string(shared::VAPID_PUBLIC_KEY)?;
        env.call_method(&activity, "requestPush", "(Ljava/lang/String;Z)V", &[(&vapid).into(), prompt.into()])?;
        Ok(())
    };

    let ctx = ndk_context::android_context();
    let Ok(vm) = (unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }) else {
        return;
    };
    let Ok(mut env) = vm.attach_current_thread() else {
        return;
    };
    if let Err(e) = inner(&mut env) {
        let _ = env.exception_clear();
        tracing::warn!("counted: requestPush unavailable: {e}");
    }
}

/// `CountedPushService.reminderSentence` (packages/mobile/android-kotlin/CountedPushService.kt): the
/// lock-screen sentence of a pushed reminder, or null for the generic line (backlog 14.8). The push
/// service may load this library in a process where the app never started, or beside a running one:
/// this entry runs no `main()`, no Dioxus runtime and no process-wide state, only the store key it is
/// handed. A panic is caught here, never unwound into the JVM.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_dioxus_main_CountedPushService_reminderSentence<'l>(
    mut env: jni::JNIEnv<'l>,
    _service: jni::objects::JObject<'l>,
    dir: jni::objects::JString<'l>,
    key: jni::objects::JByteArray<'l>,
    lang: jni::objects::JString<'l>,
    record: jni::objects::JString<'l>,
) -> jni::sys::jstring {
    let sentence = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir: String = env.get_string(&dir).ok()?.into();
        let key: [u8; 32] = env.convert_byte_array(&key).ok()?.try_into().ok()?;
        let lang: String = env.get_string(&lang).ok()?.into();
        let record: String = env.get_string(&record).ok()?.into();
        ui::projects::lock_screen_sentence(std::path::Path::new(&dir), &key, &lang, &record)
    }))
    .ok()
    .flatten();
    match sentence.and_then(|s| env.new_string(s).ok()) {
        Some(s) => s.into_raw(),
        None => std::ptr::null_mut(),
    }
}

/// iOS asks once whatever `prompt` says: after the first answer the call returns it silently.
#[cfg(target_os = "ios")]
pub fn request_push(_prompt: bool) {
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2::MainThreadMarker;
    use objc2_foundation::NSError;
    use objc2_ui_kit::UIApplication;
    use objc2_user_notifications::{UNAuthorizationOptions, UNUserNotificationCenter};

    ios::add_delegate_methods();

    let granted_handler = RcBlock::new(|granted: Bool, _error: *mut NSError| {
        if !granted.as_bool() {
            return;
        }
        // The completion handler runs on a background queue; registration is main-thread only.
        dispatch2::DispatchQueue::main().exec_async(|| {
            if let Some(mtm) = MainThreadMarker::new() {
                UIApplication::sharedApplication(mtm).registerForRemoteNotifications();
            }
        });
    });
    UNUserNotificationCenter::currentNotificationCenter().requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound | UNAuthorizationOptions::Badge,
        &granted_handler,
    );
}

#[cfg(target_os = "ios")]
mod ios {
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::sel;
    use objc2_foundation::{NSData, NSError};

    extern "C-unwind" fn did_register(_this: &AnyObject, _cmd: Sel, _app: &AnyObject, token: &NSData) {
        let hex: String = token.to_vec().iter().map(|b| format!("{b:02x}")).collect();
        if let Err(e) = ui::common::write_push_token(&hex) {
            tracing::error!("counted: could not write the push token: {e}");
        }
    }

    extern "C-unwind" fn did_fail(_this: &AnyObject, _cmd: Sel, _app: &AnyObject, error: &NSError) {
        tracing::warn!("counted: APNs registration failed: {}", error.localizedDescription());
    }

    /// tao declares its `AppDelegate` class while building the event loop - inside `launch`, so
    /// after `main` - and implements none of the remote-notification callbacks. Adding them to the
    /// registered class at runtime is the only seam short of forking tao; it happens on the first
    /// `request_push`, which a Dioxus effect issues once the app is running.
    pub fn add_delegate_methods() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let Some(class) = AnyClass::get(c"AppDelegate") else {
                tracing::error!("counted: no AppDelegate class - tao renamed it");
                return;
            };
            let class = class as *const AnyClass as *mut AnyClass;
            unsafe {
                objc2::ffi::class_addMethod(
                    class,
                    sel!(application:didRegisterForRemoteNotificationsWithDeviceToken:),
                    std::mem::transmute::<
                        extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &NSData),
                        objc2::runtime::Imp,
                    >(did_register),
                    c"v@:@@".as_ptr(),
                );
                objc2::ffi::class_addMethod(
                    class,
                    sel!(application:didFailToRegisterForRemoteNotificationsWithError:),
                    std::mem::transmute::<
                        extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &NSError),
                        objc2::runtime::Imp,
                    >(did_fail),
                    c"v@:@@".as_ptr(),
                );
            }
        });
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn install() {
    #[cfg(target_os = "android")]
    let platform = shared::PushPlatform::Android;
    #[cfg(target_os = "ios")]
    let platform = shared::PushPlatform::Ios;
    ui::common::set_native_push(ui::common::NativePush {
        platform,
        request: std::sync::Arc::new(request_push),
    });
}
