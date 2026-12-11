//! Own browser registrations and release them in the reverse order of acquisition.
use super::dom::report;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Event, EventTarget, IntersectionObserver, ResizeObserver};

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

#[derive(Default)]
pub(super) struct Resources {
    listeners: Vec<Listener>,
    intersection: Option<Intersection>,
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
        target.add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())?;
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
        self.intersection = Some(Intersection {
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
