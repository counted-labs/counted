use dioxus::prelude::*;

/// The sliding thumb of a `.segmented` control (native-feel.css), first child of the control,
/// moved to `index` of `count` equal segments.
#[component]
pub fn SegmentThumb(index: usize, count: usize) -> Element {
    rsx! {
        span {
            class: "segmented-thumb",
            aria_hidden: "true",
            style: "--segment-index: {index}; --segment-count: {count}",
        }
    }
}
