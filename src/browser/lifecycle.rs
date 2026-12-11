//! Own browser registrations and release them in the reverse order of acquisition.
use super::dom::report;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Event, EventTarget, IntersectionObserver, MutationObserver, ResizeObserver};

struct Listener {
    target: EventTarget,
    name: String,
    callback: Closure<dyn FnMut(Event)>,
}
impl Drop for Listener {
    fn drop(&mut self) {
        report(
            self.target.remove_event_listener_with_callback(
                &self.name,
                self.callback.as_ref().unchecked_ref(),
            ),
            "remove listener",
        );
    }
}
type IntersectionCallback = Closure<dyn FnMut(js_sys::Array, IntersectionObserver)>;
type ResizeCallback = Closure<dyn FnMut(js_sys::Array, ResizeObserver)>;
struct Intersection {
    observer: IntersectionObserver,
    _callback: IntersectionCallback,
}
impl Drop for Intersection {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
struct Resize {
    observer: ResizeObserver,
    _callback: ResizeCallback,
}
impl Drop for Resize {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

type MutationCallback = Closure<dyn FnMut(js_sys::Array, MutationObserver)>;
struct Mutation {
    observer: MutationObserver,
    _callback: MutationCallback,
}
impl Drop for Mutation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
#[derive(Default)]
pub(super) struct Resources {
    listeners: Vec<Listener>,
    intersection: Vec<Intersection>,
    mutation: Vec<Mutation>,
    resize: Option<Resize>,
}
impl Resources {
    pub(super) fn on(
        &mut self,
        target: &EventTarget,
        name: &str,
        f: impl FnMut(Event) + 'static,
    ) -> Result<(), JsValue> {
        let callback = Closure::<dyn FnMut(Event)>::new(f);
        if matches!(
            name,
            "pointermove" | "pointerenter" | "pointerleave" | "scroll" | "resize"
        ) {
            let options = web_sys::AddEventListenerOptions::new();
            options.set_passive(true);
            target.add_event_listener_with_callback_and_add_event_listener_options(
                name,
                callback.as_ref().unchecked_ref(),
                &options,
            )?;
        } else {
            target.add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())?;
        }
        self.listeners.push(Listener {
            target: target.clone(),
            name: name.into(),
            callback,
        });
        Ok(())
    }
    pub(super) fn intersection(
        &mut self,
        observer: IntersectionObserver,
        callback: IntersectionCallback,
    ) {
        self.intersection.push(Intersection {
            observer,
            _callback: callback,
        });
    }
    pub(super) fn mutation(&mut self, observer: MutationObserver, callback: MutationCallback) {
        self.mutation.push(Mutation {
            observer,
            _callback: callback,
        });
    }
    pub(super) fn resize(&mut self, observer: ResizeObserver, callback: ResizeCallback) {
        self.resize = Some(Resize {
            observer,
            _callback: callback,
        });
    }
}
