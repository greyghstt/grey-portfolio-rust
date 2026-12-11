use super::dom::{low_motion, reduced, report};
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Animation, AnimationPlayState, Element};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Effect {
    Reveal,
    Filter,
}
thread_local! {
    static ACTIVE: RefCell<Vec<(Effect, Animation)>> = const { RefCell::new(Vec::new()) };
}
pub(super) fn cancel(effect: Option<Effect>) {
    ACTIVE.with(|a| {
        a.borrow_mut().retain(|(kind, animation)| {
            if effect.is_none() || effect == Some(*kind) {
                animation.cancel();
                false
            } else {
                !matches!(
                    animation.play_state(),
                    AnimationPlayState::Idle | AnimationPlayState::Finished
                )
            }
        })
    });
}

pub(super) fn animate(el: &Element, effect: Effect, delay: f64) {
    if reduced() || low_motion() {
        return;
    }
    // Use the browser's Web Animations API through a Rust binding, without authored JS logic.
    let Ok(fun) = js_sys::Reflect::get(el, &JsValue::from_str("animate")) else {
        return;
    };
    let Ok(fun) = fun.dyn_into::<js_sys::Function>() else {
        return;
    };
    let (offset, opacity, duration, easing, end) = match effect {
        Effect::Reveal => (
            22.0,
            0.42,
            520.0,
            "cubic-bezier(.16,1,.3,1)",
            "translateY(0)",
        ),
        Effect::Filter => (8.0, 0.55, 210.0, "ease-out", "none"),
    };
    let frames = js_sys::Array::new();
    for (opacity, transform) in [
        (opacity, format!("translateY({offset}px)")),
        (1.0, end.to_string()),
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
        ("easing", easing.into()),
        ("fill", "backwards".into()),
    ] {
        report(
            js_sys::Reflect::set(&opts, &k.into(), &v),
            "animation options",
        );
    }
    match fun.call2(el, &frames, &opts) {
        Ok(value) => {
            if let Ok(animation) = value.dyn_into::<Animation>() {
                ACTIVE.with(|a| {
                    let mut a = a.borrow_mut();
                    a.retain(|(_, animation)| {
                        !matches!(
                            animation.play_state(),
                            AnimationPlayState::Idle | AnimationPlayState::Finished
                        )
                    });
                    a.push((effect, animation));
                });
            }
        }
        Err(error) => report::<()>(Err(error), "animate"),
    }
}
