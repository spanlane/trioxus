//! Declarative Dioxus component facade for canvas presentation.

use dioxus::prelude::*;

/// Properties for the `<TrioxusCanvas>` component.
#[derive(Clone, PartialEq, Props)]
pub struct TrioxusCanvasProps {
    #[props(default)]
    pub id: String,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub style: String,
    #[props(default)]
    pub tabindex: Option<String>,
    #[props(default)]
    pub onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub onfocus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub onblur: Option<EventHandler<FocusEvent>>,
    #[cfg(all(not(target_arch = "wasm32"), feature = "dioxus-native"))]
    #[props(default)]
    pub custom_widget: Option<dioxus_native_dom::CustomWidgetAttr>,
}

/// Declarative cross-platform graphics canvas component for Dioxus applications.
#[component]
pub fn TrioxusCanvas(props: TrioxusCanvasProps) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let tabindex = props.tabindex.clone().unwrap_or_else(|| "0".to_string());
        if props.onmounted.is_none() && props.onfocus.is_none() && props.onblur.is_none() {
            return rsx! {
                canvas {
                    id: "{props.id}",
                    class: "{props.class}",
                    style: "{props.style}",
                    tabindex: "{tabindex}",
                    "data-tricore-viewport": "active",
                }
            };
        }
        rsx! {
            canvas {
                id: "{props.id}",
                class: "{props.class}",
                style: "{props.style}",
                tabindex: "{tabindex}",
                "data-tricore-viewport": "active",
                onmounted: move |evt| {
                    if let Some(handler) = &props.onmounted {
                        handler.call(evt);
                    }
                },
                onfocus: move |evt| {
                    if let Some(handler) = &props.onfocus {
                        handler.call(evt);
                    }
                },
                onblur: move |evt| {
                    if let Some(handler) = &props.onblur {
                        handler.call(evt);
                    }
                },
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        #[cfg(feature = "dioxus-native")]
        if let Some(widget) = props.custom_widget.clone() {
            return rsx! {
                object {
                    id: "{props.id}",
                    class: "{props.class}",
                    style: "{props.style}",
                    "data": widget,
                    tabindex: props.tabindex,
                    "data-tricore-viewport": "active",
                    onmounted: move |evt| {
                        if let Some(handler) = &props.onmounted {
                            handler.call(evt);
                        }
                    },
                    onfocus: move |evt| {
                        if let Some(handler) = &props.onfocus {
                            handler.call(evt);
                        }
                    },
                    onblur: move |evt| {
                        if let Some(handler) = &props.onblur {
                            handler.call(evt);
                        }
                    },
                }
            };
        }

        rsx! {
            div {
                id: "{props.id}",
                class: "{props.class}",
                style: "{props.style}",
                "data-tricore-viewport": "active",
            }
        }
    }
}
