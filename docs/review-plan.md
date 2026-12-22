# Review groups for Relay

**Proposal for local agent edits and GitHub PRs, starting with Next.js.** [Try the walkthrough](review-walkthrough.html) · [Research and trade-offs](review-evidence.md) · [Current behavior](git.md)

Build a second way to navigate the existing diff. **Group by the behavior you need to understand, order by what could go wrong, then compress repeated work inside each group.** Those are three separate decisions. A repeated permission change can deserve first place. A single file can contain three unrelated decisions.

Start with TypeScript and TSX on disk, in the Commit panel. Support immutable GitHub comparisons through the same analysis interface. Keep Files available throughout. The first release should work without an AI service, a running Next.js app, a clean checkout or an installed project dependency tree.

## Start with 30–100 files and thousands of changed lines

The first screen should answer **what system did the agent build, where does it change behavior, and what should I inspect first?** Removing whitespace and sorting files by risk won’t answer that. A new endpoint, a schema change, a client flow and a service extraction can all be part of the same operation. Give the reviewer three levels.

1. **System overview.** Show an ordered outline of independent flows, shared contracts and unexplained changes. For each flow show its entry, observable result, most consequential change and number of deferred edits. Keep the highest-priority decision open in the real diff. Use a short list with cross-links instead of a node diagram with hundreds of edges.
2. **Trace one flow.** Follow the important decisions across files. Inspect write order, failure handling and the tests that exercise it. For a refactor, start with the old responsibility, where it went and what changed along the way. Choose the next decision without having to read every helper first.
3. **Account for the rest.** Expand any step to all its edits in original file context. Show repeated instances, unresolved relationships, unpaired deletions and supporting code. Keep a separate list of unchecked work and a session checkpoint. A 10% first pass is useful only if it points to the right deeper reading.

### Walk through a real change

[Open the interactive study](review-walkthrough.html) of [Cal.com’s inbound calling PR](https://github.com/calcom/cal.diy/pull/23890/files). This single change added a subsystem, split a 1,293-line React component and changed repository access. The walkthrough uses all 74 file paths and 284 GitHub patch hunks. The seven groups, questions and outlines are hand-curated targets for development. Links open the actual source on GitHub. Relay’s own line comparison may produce different hunk boundaries.

| Suggested order | Hunks | First question |
| --- | ---: | --- |
| 1. Provision an inbound agent | 45 | If two setups overlap, what happens to the external and database writes made before the conflict response? |
| 2. Change the event type | 23 | Do provider tools, prompt and stored ID stay in sync after a partial failure? |
| 3. Remove an agent | 8 | How do removing a step and deleting a workflow differ when remote cleanup fails? |
| 4. Split the configuration UI | 43 | Does Save submit the right form and ID for the active tab? |
| 5. Webhook and billing | 42 | Does the new lookup still identify the right account? |
| 6. Rewire service dependencies | 117 | Which calls simply change their receiver, and where does the selected operation change too? |
| 7. Icons and copy | 6 | Do the labels match the new actions? |

Try **Group 1 → L604 → Files**. That line is deep in one 110-line addition inside a 23-hunk file. Switch back, then inspect **Group 6**. The same file shows up for a different reason. Its prompt change belongs to Group 2. The same hunk can provide context to several groups while counting once. In **Group 4**, expand **Trace 855 matching lines** to compare origins and destinations. The questions guide inspection and do not claim defects.

**Why this order?** The first flow contains a sequence of potentially independent writes and a conflict branch. Its [service method](https://github.com/calcom/cal.diy/blob/9fdb9335c2f533c95d02cfd8c2a030f10b867313/packages/features/calAIPhone/providers/retellAI/services/AgentService.ts#L506-L615) and the [conditional database update](https://github.com/calcom/cal.diy/blob/9fdb9335c2f533c95d02cfd8c2a030f10b867313/packages/lib/server/repository/PrismaPhoneNumberRepository.ts#L525-L540) explain more together than either file alone. The 117-hunk wiring group is larger but can wait until the reviewer understands the new lifecycle. Static labels like `createInboundAgent → updateInboundAgentId · 409` suffice. A human or an optional model can phrase the question.

### Interaction contract

- **One sidebar, one real file.** Add Files / Groups above the Commit change list and Groups beside Files and Discussion for PRs. Keep the existing split, unified, wrapped and folded views. Highlight the active range in the gutter. Show a short reason and a link to the other changes in this file. No synthetic multi-file patch.
- **Two directions of navigation.** A group expands to ordered edits with symbol, path and line. A file lists its groups at their original lines. Selecting a different edit in the diff updates the selection in both lists. Scrolling alone never changes the queue. Preserve active side, line and scroll across mode switches. In narrow panes put details in a popover and keep the path and next action visible.
- **Keys follow the visible mode.** J/K and the difference arrows move between groups at overview level and between edits after drilling in. Return opens a group and Escape restores the previous level before leaving review. Each collapsed set gets one stop with an example, count, paths and expansion control. Expand in place to inspect every member. Stop at the ends. In Files retain existing navigation. PR brackets go to adjacent files in Files mode, with a way back to the group. Thread jumps take precedence and preserve a return location. Respect editor focus, comment boxes and custom bindings. G is only a walkthrough shortcut.
- **Never equate a visit with a check.** Show “7 groups · 284 hunks · 74 files” in the study. In Relay use the actual edit count and explicit local edit checks. A collapsed set still contributes all its edits to the denominator. The end shows unchecked edits, uninspected files and unresolved threads. Keep file Viewed, drafts, approval, staging and Commit checkboxes independent. No automatic checks or approval. Keep whole-file controls in Files. Let the reviewer undo a check, show all members or promote an exception.
- **Make uncertainty visible.** Files opens immediately. Offer Groups once a stable queue is ready. Keep Files as the initial default and remember an explicit preference. Never reorder under the cursor. When the agent writes again, flag the stale comparison, offer Refresh and retain focus by verified anchor where possible.

## How to form the groups

### 1. Preserve exact coverage

Capture both sides before highlighting. The [diff engine](../src/git/diff.rs) currently uses `similar` line operations, a 300 ms diff timeout and separate split and unified row indices. [Highlighting](../src/git/diff/highlight.rs) expands tabs and trims line endings. Rendered text and hunk indices cannot identify source bytes reliably.

Extract one shared line comparison with old and new ranges. Analyze the original UTF-8 bytes. Render the selected file from the same comparison or verify its revision and ranges before jumping. A second timed diff can produce a different alignment. Keep syntax styles and word highlighting off the background indexing path.

| Proposed value | Contents |
| --- | --- |
| Snapshot | Project, comparison kind, resolved base and head or local generation, old and new paths, content identities, file status and rule version |
| Edit | Snapshot-scoped ID, old and new byte spans and 1-based line ranges, enclosing symbol, underlying operation IDs, evidence and any reason to keep expanded |
| Relation | From, to, kind, supporting source span and resolution status on each side |
| Group | Primary member IDs, ordered stops, related links, title and explanation. Check state belongs to edit IDs. |

Start with one edit per changed operation. Split at disjoint, aligned statement or declaration boundaries only when both sides map cleanly. Pair by enclosing symbol, syntax role and unique unchanged neighbors. Keep ambiguous replacements together. If a single line changes both an argument and a guard, expose the whole line at the higher priority. Link separated signature and body edits without including unchanged text in the count.

**Invariant** — every changed old and new line has exactly one primary owner. Insertions and deletions have one empty side. Links to other groups and context lines have zero weight. Every file also needs a disposition, including pure renames, mode changes, symlinks, binary files and read failures. Give non-text changes explicit file entries. On any coverage mismatch discard that file’s grouping and show the original comparison. Never turn a failed read into an empty file.

### 2. Establish meaning before looking for repetitions

Parse both versions with the existing [Tree-sitter setup](../src/language/jsx/scan.rs). Extract declarations, lexical bindings, imports, exports, calls, JSX props, directives, return expressions and test references. Compare syntax kinds, fields, ordering and exact leaf text, including [anonymous tokens](https://tree-sitter.github.io/tree-sitter/using-parsers/2-basic-parsing.html). Keep comments and line-sensitive constructs. Parse errors, missing nodes, unsupported languages or ambiguous scope keep the affected changes expanded.

Build separate before and after graphs. Start with unambiguous relative module paths and explicit imports, aliases and re-exports. Track deleted relationships too. For typical Next.js `@/` aliases, read the matching package’s [TypeScript resolution settings](https://www.typescriptlang.org/docs/handbook/modules/reference.html#paths) on each side. Respect monorepo boundaries. Treat ambiguous barrels, dynamic imports, shadowing and missing configuration as unresolved. Resolve unchanged intermediates on demand within a budget. A shared spelling such as `id` proves nothing.

If these limits leave too many cases unresolved, add an isolated, read-only helper using Relay’s [bundled TypeScript](../package.json). Give each side a separate [CompilerHost](https://github.com/microsoft/TypeScript/wiki/Using-the-Compiler-API) over supplied snapshot files and trusted standard libraries. Ask for definitions, aliases and references in batches. No fallback to checkout files, project plugins, installs or execution of PR code. Adapt UTF-16 offsets explicitly. The [editor resolver](../src/language/jsx/resolve.rs) reads the live project and is unsuitable for a PR base.

### 3. Connect edits around decisions

1. Seed groups with changed contracts, sources of values, mutations, predicates, rendered outcomes and independent effects. Keep unsupported or unexplained edits visible as their own stops.
2. Use strong links for a changed binding and its changed uses, a resolved parameter or prop flowing to a specific consumer, a changed action and its caller, and a test directly exercising that behavior. Attach a test through the specific call or render it exercises. Resolve both sides for moves or renames.
3. Walk a changed value through simple assignments and wrappers. Connect endpoints on that same flow. Stop automatic merging at a different effect, an unresolved edge or a widely shared helper. Shared directory, route, unchanged API, function or edit shape may suggest links, never force a merge. Two unrelated hooks in the same component stay separate.
4. For competing groups, assign the edit to the closest seed by verified flow distance. Break ties by priority then stable path and span. Show secondary links. If a shared contract affects many independent behaviors, make the contract its own group and link each consumer. Collapse cycles for traversal. Avoid taking connected components of the whole import graph.
5. Give each group the highest priority of any member. Order groups by **sensitive boundary or destructive effect → behavior or unresolved change → supporting evidence → verified presentation-only changes**. Within a group show the smallest necessary origin, then exceptions, actual effects, tests and repeated support. A removed guard or weakened assertion becomes a lead edit. Prefer fewer file switches only among ties. Use path and original line to make ties reproducible.

Keep the reason for each edge. A reviewer should be able to ask why two edits are together and see “passes canRefund to Footer at line 16”. This follows the changed-definition approach in [ClusterChanges](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/barnett2015hdh.pdf). The ordering is a product hypothesis. [File position affected one of two seeded defects](https://arxiv.org/abs/2208.04259), and [decomposition alone did not increase detected defects](https://arxiv.org/abs/1805.10978).

### 4. Compress only the part that matches

Use two passes. First find candidates by operation, syntax role and enclosing context. Then compare a strict before → after template with explicitly allowed holes. Index templates by fingerprint, verify matches structurally and keep the actual substitutions for display. Preserve literals, operators, prop names, argument indices, control flow, call targets and runtime boundaries unless a particular rule explicitly permits variation. Count distinct sites. Start with three matches to earn a collapsed set. Never force everything into the most common pattern.

For example, a wrapper rule can vary the child component **only** along a resolved chain. Require an unchanged target at each site, the same incoming binding passed once under the same name, no other use of that binding, and no new side effects. Keep source and final consumer expanded. Reject defaults, spreads, overrides, coercions, rest capture, conditional paths, key/ref changes, additional sinks and runtime crossings. Compare nearby candidates against the template and surface each deviation with its differing expression. A missing expected edit is only a linked question if the call site can be resolved. Never fabricate a changed line.

| Candidate | Treatment | Reason to promote |
| --- | --- | --- |
| Formatting | First allow only horizontal spacing outside tokens with identical complete syntax and unchanged line breaks. Compare the entire owning construct and its boundaries. | JSX text, literals, templates, regex, comments, directives, automatic semicolon insertion, operator changes or parse recovery. Broader formatter equivalence can wait. |
| Prop or parameter threading | Group the source, verified forwards and sink. Collapse exact forwards after validation. | Value transformed, serialized, persisted, logged, cached, passed to a new target or used in a condition. |
| Parameter reorder | Show a mapping such as `(id, options) → (options, id)` and the matching call sites. Keep the definition and callers expanded initially. | [Evaluation order](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-runtime-semantics-argumentlistevaluation), defaults, getters, spreads, overloads, callbacks, external consumers or an unmatched caller. Same-typed arguments can silently swap. |
| JSX attributes or object keys | Annotate a permutation. Preserve source order. | [Last-write wins](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Spread_syntax#overriding_properties), enumeration, evaluation and prop overrides. |
| Renames, moves, imports | Link old and new definitions and show residual edits. Keep public contract changes expanded. | Route path changes, shadowing, reflective strings, side-effect imports and [type versus value emit](https://www.typescriptlang.org/tsconfig/verbatimModuleSyntax.html). |
| Tests, generated output, lockfiles | Link to implementation, generator or manifest where known. Present independent changes explicitly. | Deleted tests, weaker assertions, snapshot churn, new scripts, dependency sources or integrity changes. A generated label alone cannot justify folding. |

A precise repeated edit can still be wrong everywhere. Always expose one real example, the list of affected sites and all exceptions. A repeated authorization change remains expanded even if every copy is identical.

## Whole systems and refactors need different analysis

### New code has no before-side match

A single addition can be a 400-line module. Index its exported declarations, handlers, effects and top-level initializers. Within large functions identify branches, validation, writes, response paths and error handling. Use ordered, non-overlapping statement ranges for accounting. Nest these under their enclosing symbol in the UI. Keep braces, comments, imports and any unassigned lines with the nearest owning construct or a visible remainder. Do the same for whole-file deletions on the old side.

Build the outline from **entry → decision → effect** paths. Recognize routes, exported actions, form submissions, event handlers, jobs and public package exports as entries. Recognize responses, database writes, external calls, invalidations, redirects and rendered decisions as results. Preserve observed statement order and branch conditions. Label concurrent or unresolved paths. An import alone cannot establish execution order. Tracing must work backwards from an important write even when a framework dispatch edge is missing.

- Use the first consequential branch or effect as the lead. Link its immediate caller and the data contract above it. Keep later error handling beside the operation that may fail. Include one successful and one exceptional path where present.
- Group create, update and delete separately even if all touch the same table. Show the common schema once with links from every affected operation. Deduplicate shared path prefixes. When several endpoints only wrap one new service decision, make that decision primary.
- Ensure every new export and deletion is reachable from a group or the explicit **Unconnected changes** list. New unreferenced files, removed checks, config changes and unrelated agent cleanup are particularly useful here. Do not equate lack of a resolved caller with dead code.
- For large groups, split first by independent entry/effect pairs, then by branches within an operation. Prototype a six-to-ten-item overview with drill-down. If the change contains more independent decisions, show them all with search and an unfinished count. Never force a quota.

### Refactors need old-to-new correspondence

Build a cross-file index of removed and added declarations, statement runs and JSX subtrees. Use exact fingerprints and rare shared token sequences to find candidates before doing more expensive comparisons. Restrict candidates by syntax role, then verify structure, binding identity and surrounding effects. Ignore ubiquitous fragments as anchors. Avoid comparing every old node with every new node.

| Situation | What to present |
| --- | --- |
| One component split into hooks, forms and dialogs | Show each old responsibility → destination, then unmatched old and new ranges. A one-to-many split needs several links. Distinguish copies where the original still exists. |
| Moved with edits | Offer **Compare with origin** for old block versus new block. Lead with changed predicates, arguments, state lifetime, effects and errors. Keep the actual deletion and addition reachable. Only real revision lines can receive comments. |
| Dependency injection across services | Start at constructor and provider wiring. Show one instance of each transformation, affected symbols, destinations and deviations. Verify that method target and arguments still match before collapsing a call. |
| Ambiguous match, deleted fallback or changed execution context | Keep both sides expanded and explain the uncertainty. Never pair an unmatched deletion with the closest-looking addition merely to reduce the count. |

In the [measured example](review-evidence.md), 855 lines had matching text across a component split. Matching a hook body does not establish that its dependencies, ownership or mount timing are unchanged. Compare those first. Treat old and new spans as separately owned changes even when one comparison displays both.

## Next.js rules that change the review order

Detect the package, router and installed or declared framework version per snapshot. Support mixed `app/`, `pages/` and `src/` roots. Read configuration as data. If a custom extension, bundler alias or version cannot be resolved, explain the uncertainty. Avoid hard-coding current cache defaults into reviews of older projects.

| Signal | Proposed review behavior |
| --- | --- |
| [App Router conventions](https://nextjs.org/docs/app/getting-started/project-structure), [route handlers](https://nextjs.org/docs/app/api-reference/file-conventions/route), [proxy or middleware](https://nextjs.org/docs/app/api-reference/file-conventions/proxy) | Derive URL and layout ancestry on both sides. Account for route groups, dynamic segments and slots. Promote changed paths, HTTP methods, matchers and redirects even when the moved body matches. Link layouts to affected routes without merging the entire app. |
| [React client boundaries](https://react.dev/reference/rsc/use-client) and [Next.js composition](https://nextjs.org/docs/app/getting-started/server-and-client-components) | Trace runtime module imports separately from JSX nesting. Mark server, client, both or unknown per use. Ignore erased type edges for runtime reachability. Compare old/new client reachability, including unchanged modules newly pulled across a boundary. Passing server-rendered children through a client slot does not itself make their modules client imports. |
| Props across the boundary | Promote the first new value crossing and inspect its source, payload and serialization. A later unchanged forward can be supporting. A fallback, spread, callback or changed serialization remains a decision. Show unknown payloads as questions. |
| [Server Functions](https://react.dev/reference/rsc/use-server) and [authorization](https://nextjs.org/docs/app/guides/data-security) | Recognize function- and module-level directives. Treat these as callable server operations. Connect the form or caller to validation, resource authorization, mutation and response. Distinguish a server reference from an ordinary client import. Highlight removed guards even if the UI still hides the action. |
| [Caching](https://nextjs.org/docs/app/api-reference/directives/use-cache) and [invalidation](https://nextjs.org/docs/app/api-reference/functions/revalidatePath) | Link matching literal paths and tags, then inspect changed key inputs, captured values, fetch options and post-write invalidation. Keep dynamic matches uncertain. Cross-check user or tenant scope. |
| [Pages Router data](https://nextjs.org/docs/pages/building-your-application/data-fetching/get-server-side-props) | Link data loaders to exposed props and consumers. Inspect API handlers and redirects independently. Do not apply App Router server component assumptions. |
| [React state identity](https://react.dev/learn/preserving-and-resetting-state) and [effects](https://react.dev/reference/react/useEffect) | Promote key, component position, dependency, cleanup, callback capture, form target and provider changes. Moving unchanged JSX between conditional branches can still affect state. |
| [Next.js codemods](https://nextjs.org/docs/app/guides/upgrading/codemods) | Group repeated migration patterns. Pull unresolved markers, temporary casts, newly async boundaries and exceptional callers to the front. |

Framework rules provide evidence for grouping and promotion. They cannot certify authorization, transactional behavior or semantic equivalence.

## Implementation sequence

Keep analysis independent of GPUI. Follow the [source guide](../ARCHITECTURE.md) and split each milestone into independently tested commits. The first useful release includes steps 1–4 with compression disabled by default. Launching with only spacing and rename detection would miss the main workload.

| Step | Build | Acceptance test |
| --- | --- | --- |
| 1 · Capture and replay | Extract revision reads and shared line operations from [Git diff](../src/git/diff.rs). Introduce `src/review/` with snapshot, edit, relation and coverage modules. Add a test-only report of paths, ranges, group reasons and costs. | Replay the two [large Next.js cases](review-evidence.md) and a local checkout. Account for all changed lines and file states with no UI dependency. Repeated analysis of a frozen comparison produces the same order. |
| 2 · System outline | Add syntax extraction, Next.js entry detection, symbol resolution, old/new flow graphs and ranking. Build the first pass with everything expanded. | A 300-line new module has multiple stops. Setup, update, cleanup and UI are independently navigable. A removed guard and unrelated agent change remain visible. Inspect unresolved edges before extending resolution. |
| 3 · Local Groups | Add session state under `src/app/vcs/` and a shared GPUI list under `src/app/ui/version/`. Connect [Commit](../src/app/ui/version/commit/mod.rs), [diff loading](../src/app/vcs/changes.rs), [navigation](../src/app/vcs/review.rs) and [rendering](../src/app/ui/version/diff/mod.rs). Register commands through the existing action registry. | Open a mixed file from three groups. Round-trip from a deleted line through split, unified, wrapped and folded layouts. Update one dependency during review. Preserve unrelated work and never change commit selection. |
| 4 · PR parity | Feed the same pipeline from [PR sources](../src/git/pulls/files.rs). Add a Groups tab to [Pulls](../src/app/ui/version/pulls/mod.rs). Generalize [pending line targets](../src/app/vcs/pulls/files.rs) for either comparison. Extend [PR navigation tests](../src/app/ui/version/pulls/tests.rs). | A PR with an unrelated checkout resolves both revisions correctly. Test missing blobs, rename, old-side threads, drafts, push, base change and stack navigation. Keep [submission validation](../src/git/pulls/submit.rs) unchanged. |
| 5 · Refactor comparison | Add cross-file origin matching and residual comparisons, followed by strict templates for receiver changes and prop threading. Run labels in observation mode first. | In a component split show unmatched deletions, changed hooks and new calls before the moved body. A one-off value change inside 100 similar edits is always promoted. |
| 6 · Controlled compression | Enable each validated rule independently. Add local check, undo, promote and expand-all actions. Add commit history and branch comparison adapters after local and PR behavior agree. | Reviewers can recover every source line. A broken or slow rule can be disabled without losing ordinary review. Repeat evaluation after parser or framework changes. |

### Performance and an agent that keeps editing

- **Pin inputs.** Local uses the resolved HEAD and captured disk bytes, including untracked files. [Status](../src/git/status.rs) disables rename detection, so pair likely moves independently of Git status. Preserve staged versus unstaged semantics. Flag unsaved buffers and changes during capture. A missing blob and an empty file must have different states.
- **Stream work.** Show the selected diff first. Build the manifest and syntax summaries off-thread, then resolve only needed neighbors. Batch local Git object reads. Prioritize user-selected files and cap remote concurrency. The current [PR cache](../src/app/vcs/pulls/files.rs) holds six sources and prefetches the next file. Share in-flight reads, budget by bytes and prefetch the next stop instead. Do not retain hundreds of highlighted diffs.
- **Bound latency.** Proposed targets on the development Mac for a warm 75-file, 5k-line local change are less than 100 ms additional p95 time to first diff, under 2 s to a usable outline and under 150 MB additional peak memory. Measure cold and warm runs separately, including any Node process. For remote sources show “42 / 74 analyzed” and list unresolved files. Keep the existing size and binary handling and [manifest completeness check](../src/git/pulls/mod.rs). On budget exhaustion keep unprocessed changes visible.
- **Freeze the active queue.** Use project load ID, review generation, resolved revisions and content identities to discard late results. Recheck changed paths on save, external writes, focus and refresh. Reparse dirty files and invalidate dependent traces, including config, barrel and directive changes. If invalidation is uncertain, rebuild the affected package. Publish at a deliberate refresh boundary.
- **Resume by evidence.** Keep session-local checks keyed by both source spans, enclosing binding, context and relevant dependencies. Retain only unique unchanged matches. If an unchanged wrapper now crosses a client boundary, reopen it. Present **Changed since last pass** with new edits, changed assumptions and removed previously checked work. Keep PR Viewed and draft invalidation under [existing refresh rules](../src/app/vcs/pulls/load.rs).

### How to decide whether it works

Start with at least twelve real agent changes from the intended workflow, each at least 29 files and 2,000 additions plus deletions. Include new systems, split/merge refactors, mixed changes and mechanical migrations. Keep code local. Reserve a third as held-out cases. Include a larger stress case with 300 files, 20k changed lines and repeated agent rewrites.

1. Label the decisions, critical lines, expected links and acceptable batches independently of the analyzer. Seed one subtle change in otherwise regular runs. Include adversarial JSX whitespace, swapped arguments, a removed auth check, duplicate names, a client crossing, cache scope changes and a deleted fallback.
2. Compare ordinary Files, ordered Groups without compression, and Groups with compression on comparable unseen changes. Rotate modes. Time the first correct explanation of the flow, discovery of the seeded change, and completion of review. Track file switches, reversed classifications and follow-up findings on a full-diff audit. A single-user trial guides personal defaults and cannot establish general effectiveness.
3. Report by workload. Measure first-pass share as unique added and removed lines initially displayed across the recommended trace divided by all added and removed lines. Include representative examples. Report uninspected files and unresolved edges separately. Also measure whether a reviewer can name the entry, effect, failure path and missing coverage. A seven-item outline is not a seven-hunk review.
4. Gate release on complete coverage, correct side/line jumps, no automatic decisions, and zero missed seeded critical changes in the first-pass queue. Disable a folding rule on any consequential false fold. Target 99% or better precision for proposed batches on held-out labels, reporting actual counts and sample size. Keep uncertain rules expanded. Treat 10% as a measurement to explore on repetitive changes, never a stopping condition.

**AI comes last.** If trial participants can follow the graph but struggle to name a flow, let an opt-in model propose titles, questions and related links using existing edit IDs. Require clickable evidence and reject invented IDs. Keep membership, ranking, coverage, checks and compression deterministic. No code leaves the machine by default. Compare generated labels with symbol-based ones before accepting the additional cost.
