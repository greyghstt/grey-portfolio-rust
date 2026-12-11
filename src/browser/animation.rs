use super::dom::{reduced, report};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Element;

pub(super) fn animate(el: &Element, offset: f64, delay: f64, duration: f64) {
    if reduced() {
        return;
    }
    // Use the browser's Web Animations API through a Rust binding, without authored JS logic.
    let Ok(fun) = js_sys::Reflect::get(el, &JsValue::from_str("animate")) else {
        return;
    };
    let Ok(fun) = fun.dyn_into::<js_sys::Function>() else {
        return;
    };
    let frames = js_sys::Array::new();
    for (opacity, transform) in [
        (0.42, format!("translateY({offset}px)")),
        (1.0, "translateY(0)".to_string()),
    ] {
        let k = js_sys::Object::new();
        report(
            js_sys::Reflect::set(&k, &"opacity".into(), &opacity.into()),
            "animation opacity",
        );
        report(
            js_sys::Reflect::set(&k, &"transform".into(), &transform.into()),
            "animation transform",
        );
        frames.push(&k);
    }
    let opts = js_sys::Object::new();
    for (k, v) in [
        ("duration", duration.into()),
        ("delay", delay.into()),
        ("easing", "cubic-bezier(.16,1,.3,1)".into()),
        ("fill", "backwards".into()),
    ] {
        report(
            js_sys::Reflect::set(&opts, &k.into(), &v),
            "animation options",
        );
    }
    report(fun.call2(el, &frames, &opts), "animate");
}
