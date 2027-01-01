//! Debug Android builds only: the two panics that reach no error boundary, for
//! `e2e/android/tests/process-end.spec.ts`.

use dioxus::prelude::*;

fn fail(place: &str) {
    panic!("probe: {place}");
}

#[component]
pub fn PanicProbe() -> Element {
    rsx! {
        div { id: "panic-probe", hidden: true,
            button { id: "panic-press", r#type: "button", onclick: |_| fail("a press") }
            button {
                id: "panic-task",
                r#type: "button",
                onclick: |_| {
                    spawn(async {
                        ui::common::sleep(50).await;
                        fail("a task");
                    });
                },
            }
        }
    }
}
