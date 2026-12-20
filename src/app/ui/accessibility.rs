use super::*;
use std::cell::RefCell;

struct Item {
    label: String,
    action: A,
    value: Option<bool>,
    bounds: Bounds<Pixels>,
}

#[derive(Default)]
pub(super) struct Toolbar(Rc<RefCell<Vec<Item>>>);

impl Toolbar {
    pub fn item(
        &self,
        d: Stateful<Div>,
        label: impl Into<String>,
        action: A,
        value: Option<bool>,
    ) -> Stateful<Div> {
        let items = self.0.clone();
        let label = label.into();
        d.relative().child(
            canvas(
                move |bounds, _, _| {
                    items.borrow_mut().push(Item {
                        label,
                        action,
                        value,
                        bounds,
                    });
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
    pub fn finish(self, ide: &Ide, cx: &Cx) -> impl IntoElement {
        let entity = cx.weak_entity();
        let enabled = ide.ready
            && ide.picker.mode.is_none()
            && ide.dialog.is_none()
            && ide.data.form.is_none()
            && !ide.options.open
            && ide.vcs.menu.is_none();
        canvas(
            |_, _, _| (),
            move |_, _, w, cx| {
                let items = self.0.take();
                publish(items, enabled, entity, w.to_async(cx));
            },
        )
        .absolute()
        .inset_0()
    }
}

// Relay owns a single window. Keep only weak GPUI handles between paints.
#[cfg(target_os = "macos")]
use native::publish;
#[cfg(not(target_os = "macos"))]
fn publish(_: Vec<Item>, _: bool, _: WeakEntity<Ide>, _: AsyncWindowContext) {}

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use std::ffi::CString;
    unsafe extern "C" {
        fn relay_ax_begin(enabled: bool);
        fn relay_ax_item(
            index: usize,
            label: *const std::ffi::c_char,
            value: i32,
            x: f32,
            y: f32,
            width: f32,
            height: f32,
        );
        fn relay_ax_end();
    }
    struct Snapshot {
        window: AsyncWindowContext,
        entity: WeakEntity<Ide>,
        items: Vec<Item>,
        enabled: bool,
    }
    thread_local! {
        static CURRENT:RefCell<Option<Snapshot>>=const{RefCell::new(None)};
    }

    pub(super) fn publish(
        items: Vec<Item>,
        enabled: bool,
        entity: WeakEntity<Ide>,
        window: AsyncWindowContext,
    ) {
        if cfg!(test) {
            return;
        }
        CURRENT.with_borrow_mut(|current| {
            if let Some(old) = current
                && old.enabled == enabled
                && old.items.len() == items.len()
                && old.items.iter().zip(&items).all(|(a, b)| {
                    a.label == b.label
                        && a.action == b.action
                        && a.bounds == b.bounds
                        && a.value == b.value
                })
            {
                return;
            }
            // All calls run on the AppKit thread. The bridge copies each UTF-8 label.
            unsafe {
                relay_ax_begin(enabled);
                for (i, item) in items.iter().enumerate() {
                    let b = item.bounds;
                    let Ok(label) = CString::new(item.label.as_str()) else {
                        continue;
                    };
                    relay_ax_item(
                        i,
                        label.as_ptr(),
                        item.value.map_or(-1, i32::from),
                        b.origin.x.into(),
                        b.origin.y.into(),
                        b.size.width.into(),
                        b.size.height.into(),
                    );
                }
                relay_ax_end();
            }
            *current = Some(Snapshot {
                window,
                entity,
                items,
                enabled,
            });
        });
    }

    // AppKit dispatches this on the next main-loop turn, outside GPUI rendering.
    #[unsafe(no_mangle)]
    extern "C" fn relay_ax_press(index: usize) {
        let command = CURRENT.with_borrow(|slot| {
            let snapshot = slot.as_ref().filter(|s| s.enabled)?;
            Some((
                snapshot.window.clone(),
                snapshot.entity.clone(),
                snapshot.items.get(index)?.action.clone(),
            ))
        });
        if let Some((mut window, entity, action)) = command {
            let _ = window.update(|w, cx| entity.update(cx, |v, cx| v.act(action, w, cx)));
        }
    }
}
