use ui::evening_reminder::{ReminderPlan, Schedule};

#[cfg(target_os = "android")]
fn schedule(s: Schedule) {
    use jni::objects::JValue;
    let ctx = ndk_context::android_context();
    let Ok(vm) = (unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }) else { return };
    let Ok(mut env) = vm.attach_current_thread() else { return };
    let activity = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
    let result = match s.plan {
        ReminderPlan::Off => env.call_method(&activity, "cancelReminder", "()V", &[]).map(|_| ()),
        ReminderPlan::On { hour, minute, anchor, .. } => (|| {
            let epoch = shared::time::Date::from_ymd_opt(1970, 1, 1).expect("epoch");
            let title = env.new_string(&s.title)?;
            let text = env.new_string(&s.text)?;
            env.call_method(
                &activity,
                "scheduleReminder",
                "(IIJLjava/lang/String;Ljava/lang/String;Z)V",
                &[
                    JValue::Int(hour as i32),
                    JValue::Int(minute as i32),
                    JValue::Long(anchor.days_since(epoch)),
                    (&title).into(),
                    (&text).into(),
                    JValue::Bool(s.ask as u8),
                ],
            )
            .map(|_| ())
        })(),
    };
    if let Err(e) = result {
        let _ = env.exception_clear();
        tracing::warn!("counted: evening reminder unavailable: {e}");
    }
}

#[cfg(target_os = "ios")]
fn schedule(s: Schedule) {
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSArray, NSDateComponents, NSError, NSString};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNCalendarNotificationTrigger, UNMutableNotificationContent, UNNotificationRequest,
        UNNotificationSound, UNNotificationTrigger, UNUserNotificationCenter,
    };

    const IDS: [&str; 3] = ["evening-reminder-1", "evening-reminder-2", "evening-reminder-3"];
    let center = UNUserNotificationCenter::currentNotificationCenter();
    let ids: Vec<_> = IDS.iter().map(|id| NSString::from_str(id)).collect();
    center.removePendingNotificationRequestsWithIdentifiers(&NSArray::from_retained_slice(&ids));
    let ReminderPlan::On { hour, minute, days, .. } = s.plan else { return };
    if s.ask {
        let answered = RcBlock::new(|_granted: Bool, _error: *mut NSError| {});
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &answered,
        );
    }
    for (id, day) in ids.iter().zip(days) {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str("Counted"));
        content.setBody(&NSString::from_str(&s.text));
        content.setSound(Some(&UNNotificationSound::defaultSound()));
        let when = NSDateComponents::new();
        when.setYear(day.year() as isize);
        when.setMonth(day.month() as isize);
        when.setDay(day.day() as isize);
        when.setHour(hour as isize);
        when.setMinute(minute as isize);
        let trigger = UNCalendarNotificationTrigger::triggerWithDateMatchingComponents_repeats(&when, false);
        let trigger: &UNNotificationTrigger = &trigger;
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(id, &content, Some(trigger));
        center.addNotificationRequest_withCompletionHandler(&request, None);
    }
}

pub fn install() {
    ui::evening_reminder::set_reminder_scheduler(std::sync::Arc::new(schedule));
}
