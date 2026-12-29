use super::*;
use project::results::{Reporter, Runner, Status, Suite};

pub(in crate::app) struct TestResults {
    pub runner: Runner,
    pub suites: Vec<Suite>,
    pub raw: bool,
    pub complete: bool,
    pub filter: Option<Status>,
    pub collapsed: HashSet<usize>,
    pub selected: Option<(usize, usize)>,
    pub scroll: UniformListScrollHandle,
    pub detail: ScrollHandle,
}

impl TestResults {
    pub fn new(runner: Runner) -> Self {
        Self {
            runner,
            suites: Vec::new(),
            raw: false,
            complete: false,
            filter: None,
            collapsed: Default::default(),
            selected: None,
            scroll: UniformListScrollHandle::new(),
            detail: ScrollHandle::new(),
        }
    }

    pub fn add(&mut self, batch: Vec<Suite>) {
        for suite in batch {
            if suite.reset {
                let (raw, filter) = (self.raw, self.filter);
                *self = Self::new(self.runner);
                self.raw = raw;
                self.filter = filter;
                continue;
            }
            if self.selected.is_none() && self.filter.is_none_or(|s| s == Status::Failed) {
                self.selected = suite
                    .cases
                    .iter()
                    .position(|c| c.status == Status::Failed)
                    .map(|case| (self.suites.len(), case));
            }
            self.suites.push(suite);
        }
    }
}

impl Ide {
    pub(super) fn test_arguments(
        &self,
        config: &RunConfig,
        cwd: &Path,
        retry: bool,
        cx: &App,
    ) -> Result<(Option<Reporter>, Vec<String>), &'static str> {
        if !cx.global::<Preferences>().behavior.test_results {
            return Ok((None, vec![]));
        }
        let runner = config.runner(cwd);
        let mut extra = vec![];
        if retry {
            let tab = self
                .run_tab(&config.id)
                .map(|i| &self.shells.tabs[i])
                .ok_or("Test results unavailable.")?;
            let report = tab
                .results
                .as_ref()
                .filter(|r| {
                    r.complete && Some(r.runner) == runner && tab.run.as_ref() == Some(config)
                })
                .ok_or("Configuration changed. Run the full suite first.")?;
            extra = report.runner.retry(cwd, &report.suites)?;
        }
        let Some(runner) = runner else {
            return Ok((None, vec![]));
        };
        let reporter =
            Reporter::new(runner, cwd).map_err(|_| "Couldn’t create the test reporter.")?;
        let mut args = reporter.arguments();
        args.extend(extra);
        Ok((Some(reporter), args))
    }

    pub(super) fn watch_results(
        &self,
        id: EntityId,
        mut reporter: Reporter,
        cx: &mut Cx,
    ) -> TestResults {
        let results = TestResults::new(reporter.runner);
        cx.spawn(async move |weak, cx| {
            loop {
                Timer::after(Duration::from_millis(180)).await;
                // Check exit *before* reading to include the final flush. An
                // old run must never update a replaced tab or another project.
                let Ok(Some(ended)) = weak.read_with(cx, |ide, cx| {
                    ide.shells
                        .tabs
                        .iter()
                        .find(|t| t.term.entity_id() == id)
                        .map(|t| t.term.read(cx).ended())
                }) else {
                    break;
                };
                let batch;
                (reporter, batch) = cx
                    .background_executor()
                    .spawn(async move {
                        let batch = reporter.read();
                        (reporter, batch)
                    })
                    .await;
                if ended || !batch.is_empty() {
                    let _ = weak.update(cx, |ide, cx| {
                        if let Some(results) = ide
                            .shells
                            .tabs
                            .iter_mut()
                            .find(|t| t.term.entity_id() == id)
                            .and_then(|t| t.results.as_mut())
                        {
                            results.add(batch);
                            results.complete = ended;
                            if ended && results.suites.is_empty() {
                                results.raw = true;
                            }
                            cx.notify();
                        }
                    });
                }
                if ended {
                    break;
                }
            }
        })
        .detach();
        results
    }
}
