use super::*;
use std::borrow::Cow;

// Key by the exact input the inline parser sees. Reordering and undo can
// reuse entries, but an edited block can never inherit a stale source map.
#[derive(Default)]
pub(super) struct Cache(HashMap<Kind, HashMap<String, Prepared>>);

impl Cache {
    fn source(block: &Block) -> Cow<'_, str> {
        if matches!(block.kind, Kind::Heading(_)) || reading::multiline_item(block) {
            Cow::Owned(block.source())
        } else {
            Cow::Borrowed(&block.body)
        }
    }

    fn new(doc: &Document) -> Self {
        let mut cache = Self::default();
        for block in &doc.blocks {
            if !block.kind.literal() && block.kind != Kind::Divider {
                cache
                    .0
                    .entry(block.kind)
                    .or_default()
                    .entry(Self::source(block).into_owned())
                    .or_insert_with(|| Prepared::parse(block, reading::Origin::Editor));
            }
        }
        cache
    }

    pub(super) fn get(&self, block: &Block) -> Option<&Prepared> {
        self.0.get(&block.kind)?.get(Self::source(block).as_ref())
    }
}

impl Markdown {
    pub(super) fn load(raw: &Field, cx: &mut ContextMd) {
        let snapshot = raw.read(cx).text().clone();
        let parse = cx.background_executor().spawn(async move {
            let doc = Document::parse(&snapshot.to_string());
            let cache = Cache::new(&doc);
            (snapshot, doc, cache)
        });
        cx.spawn(async move |weak, cx| {
            let (snapshot, doc, cache) = parse.await;
            let _ = weak.update(cx, |v, cx| {
                if &snapshot != v.raw.read(cx).text() {
                    Self::load(&v.raw, cx);
                    return;
                }
                v.list.reset(doc.blocks.len() + 1);
                v.prepared = cache;
                v.doc = doc;
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Markdown, code_input};
    use gpui::TestAppContext;

    #[gpui::test]
    fn load_uses_latest_snapshot_and_typing_preserves_the_surrounding_source(
        cx: &mut TestAppContext,
    ) {
        cx.update(gpui_component::init);
        let old = "# 🐱\n\n- [ ] café\n\nLast";
        let mut doc = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let raw = code_input("markdown", "stale".into(), w, cx);
            let md = Markdown::new(raw.clone(), cx);
            raw.update(cx, |v, cx| v.set_value(old, w, cx));
            doc = Some(md.clone());
            gpui_component::Root::new(md, w, cx)
        });
        let doc = doc.unwrap();
        cx.run_until_parked();
        cx.update(|w, cx| {
            doc.update(cx, |v, cx| {
                assert_eq!(v.doc.source(), old);
                assert!(v.prepared.get(&v.doc.blocks[1]).is_some());
                v.edit(1, usize::MAX, w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_input(" 🦊");
        cx.run_until_parked();
        cx.update(|w, cx| {
            doc.update(cx, |v, cx| {
                let edited = "# 🐱\n\n- [ ] café 🦊\n\nLast";
                assert_eq!(v.raw.read(cx).value().as_str(), edited);
                assert!(v.prepared.get(&v.doc.blocks[1]).is_none());
                assert!(v.prepared.get(&v.doc.blocks[2]).is_some());
                v.restore(false, w, cx);
                assert_eq!(v.raw.read(cx).value().as_str(), old);
                v.restore(true, w, cx);
                assert_eq!(v.raw.read(cx).value().as_str(), edited);
            })
        });
    }
}
