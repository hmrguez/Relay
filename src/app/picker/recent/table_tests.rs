use super::{
    DatabaseAction, DatabaseTarget, Ide, IdeCommand, Page, Panel, Preferences, Relation,
    RelationKind, Settings, sources,
};
use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext, px, size};

fn setup(cx: &mut TestAppContext) -> (tempfile::TempDir, Entity<Ide>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    (root, entity.unwrap(), cx)
}

#[gpui::test]
fn cmd_e_reopens_the_selected_sqlite_table(cx: &mut TestAppContext) {
    let (root, ide, cx) = setup(cx);
    for db in ["west.db", "east.db"] {
        let path = root.path().join(db);
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(&format!(
                "CREATE TABLE fruit(name TEXT); INSERT INTO fruit VALUES ('{db}');
             CREATE TABLE unvisited(id INTEGER);"
            ))
            .unwrap();
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                v.act(IdeCommand::Sql(DatabaseAction::Open(path)), w, cx);
            })
        });
        cx.run_until_parked();
        let pos = cx.debug_bounds("table-0").unwrap().center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    }
    cx.simulate_keystrokes("cmd-e");
    cx.update(|_, cx| {
        let rows = ide.read(cx).choices(cx);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].1, "east.db");
        assert_eq!(rows[1].1, "west.db");
    });
    cx.simulate_input("FRt");
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(v.page == Page::DataSource && v.picker.mode.is_none());
        assert!(v.console.selected(None, "fruit"));
        assert_eq!(v.console.grid().rows, [["west.db"]]);
        assert_eq!(v.settings.recent_tables.len(), 2);
    });
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.act(
                IdeCommand::Sql(DatabaseAction::Forget(root.path().join("east.db"))),
                w,
                cx,
            );
        })
    });
    cx.simulate_keystrokes("cmd-e");
    cx.simulate_input("west");
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert_eq!(v.settings.recent_tables.len(), 1);
        assert_eq!(v.choices(cx)[0].0, "fruit");
    });
}

fn postgres_settings() -> Settings {
    let mut settings = Settings::default();
    let mut source = sources::Source::blank(sources::Kind::Postgres);
    source.name = "Inventory".into();
    settings.sources = vec![sources::Source::blank(sources::Kind::Postgres), source];
    for (index, schema) in [(0, "public"), (1, "store"), (1, "archive")] {
        settings.remember_table(
            DatabaseTarget::Postgres(index),
            &Relation {
                schema: Some(schema.into()),
                name: "fruit".into(),
                kind: RelationKind::Table,
            },
            1,
        );
    }
    settings.remove_source(0);
    serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap()
}

#[gpui::test]
fn cmd_e_keeps_schemas_distinct_after_removing_another_source(cx: &mut TestAppContext) {
    let (_root, ide, cx) = setup(cx);
    cx.update(|_, cx| ide.update(cx, |v, _| v.settings = postgres_settings()));
    cx.simulate_keystrokes("cmd-e");
    cx.update(|_, cx| {
        let rows = ide.read(cx).choices(cx);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, "archive.fruit");
        assert_eq!(rows[1].0, "store.fruit");
        assert_eq!(rows[1].1, "Inventory · postgres");
    });
    cx.simulate_input("store.fr");
    cx.update(|_, cx| {
        let rows = ide.read(cx).choices(cx);
        assert_eq!(rows.len(), 1);
        assert!(matches!(&rows[0].2,
            IdeCommand::Sql(DatabaseAction::OpenTable(DatabaseTarget::Postgres(0), r))
            if r.schema.as_deref() == Some("store") && r.name == "fruit"
        ));
    });
}

#[gpui::test]
#[ignore = "requires tests/postgres.sh"]
fn postgres_live_cmd_e_connects_before_browsing(cx: &mut TestAppContext) {
    let (_root, ide, cx) = setup(cx);
    let mut settings = postgres_settings();
    let source = &mut settings.sources[0];
    source.host = std::env::var("RELAY_TEST_SOCKET").unwrap();
    source
        .sql(
            "CREATE SCHEMA store; CREATE TABLE store.fruit(name text);
                INSERT INTO store.fruit VALUES ('lime')",
            true,
        )
        .unwrap();
    cx.update(|_, cx| ide.update(cx, |v, _| v.settings = settings));
    cx.simulate_keystrokes("cmd-e");
    cx.simulate_input("store.fr");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(v.console.selected(Some("store"), "fruit"));
        assert_eq!(v.console.grid().rows, [["lime"]]);
    });
}
