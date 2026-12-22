# Evidence for guided code review

**Try two separate operations.** Connect related edits to explain a behavior, then compress repetitions within that context. A shared purpose can connect very different edits. An identical edit can have different consequences in two places. Neither relationship justifies marking code reviewed.

## Three comparisons at the intended scale

I counted files, changed lines and patch hunks from two merged GitHub diffs, then checked additions and deletions against the PR metadata. The third comparison combines two adjacent commits in this repository. These are size and structure examples. Authorship by coding agents is unknown.

| Comparison | Files | Added / removed | Patch hunks | What a file list misses |
| --- | ---: | ---: | ---: | --- |
| [Cal.com #23890 · inbound calling](https://github.com/calcom/cal.diy/pull/23890/files), head `9fdb9335` | 74 | +2,981 / −1,681 | 284 | A new feature, a component split and dependency rewiring share files. One deletion accounts for 1,293 lines. |
| [Cal.com #22618 · event permissions](https://github.com/calcom/cal.diy/pull/22618/files), head `3749d559` | 31 | +1,975 / −301 | 81 | Thirteen new files contain 1,475 lines. Three new test files alone contain 700 lines. |
| Relay PR browsing and submission, `b5122a5^..5b8c5b8` | 38 | +2,617 / −113 | 64 with zero context | Seventeen new files account for 2,407 additions. A queue of hunk starts visits each new file once. |

GitHub patch hunk counts depend on context and alignment. The local comparison uses `git diff --numstat b5122a5^ 5b8c5b8`, `git diff --numstat --diff-filter=A b5122a5^ 5b8c5b8` and `git diff -U0 b5122a5^ 5b8c5b8`. Use the source ranges when comparing with Relay’s own diff.

### What can be detected cheaply?

Two probes on [#23890](https://github.com/calcom/cal.diy/pull/23890) show why refactor detection matters more than a longer list of trivial edits.

- **Receiver change.** For hunks with precisely one added and one removed line, replace the first `this.deps.` on the new side with `this.` and compare the entire line byte for byte. This found 33 hunks across five services, including 16 of 23 hunks in [AgentService.ts](https://github.com/calcom/cal.diy/blob/9fdb9335c2f533c95d02cfd8c2a030f10b867313/packages/features/calAIPhone/providers/retellAI/services/AgentService.ts). Those 66 changed lines represent only 1.4% of the PR. Confirm the injected dependencies before treating the calls as routine.
- **Component split.** Compare the [removed sheet](https://github.com/calcom/cal.diy/blob/c13aa69565a1027252a1bd187bd61d803e1a405f/packages/features/ee/workflows/components/AgentConfigurationSheet.tsx) with the 15 additions under [agent-configuration](https://github.com/calcom/cal.diy/tree/9fdb9335c2f533c95d02cfd8c2a030f10b867313/packages/features/ee/workflows/components/agent-configuration) and the new [useAgentsData hook](https://github.com/calcom/cal.diy/blob/9fdb9335c2f533c95d02cfd8c2a030f10b867313/packages/features/ee/workflows/hooks/useAgentsData.ts). Trim each line, slide a window of five lines within each file, require ASCII letters on at least three lines, and keep only windows occurring exactly once on each side. Union overlapping line positions. **855 of 1,293 old lines matched 855 of 2,015 new lines in 12 destinations.** Those pairs cover 36.7% of all added and removed lines. That leaves 438 old and 1,160 new lines outside the matches in this subset alone.

This is candidate retrieval. Windows can include comments, JSX text, punctuation and strings whose meaning depends on whitespace or context. The subset was selected manually. Neither probe measures automatic grouping accuracy, safe folding, saved time or bugs found.

### How to challenge the grouping

Use [#22618](https://github.com/calcom/cal.diy/pull/22618/files) as a counterexample to any strategy that ranks by how much code moved. Start with the permission fallback in [the create handler](https://github.com/calcom/cal.diy/blob/3749d55971629b283022f520934927fd67b2aa2c/packages/trpc/server/routers/viewer/eventTypes/heavy/create.handler.ts). Keep the read filter, client-side affordances and workflow permissions as distinct related questions. Pair the previous listing logic with the new builder and filter. Trace tests back to each question. A shared `permissions` name should never join them all into one undifferentiated group.

For the local Relay change, compare PR loading, read-only diff navigation and review submission as separate flows. Check that the extraction of syntax tests from `src/git/diff.rs` remains inspectable without interrupting the submission path. This is a coverage and layout exercise outside the target language.

### Why ordinary whitespace filtering is unsafe

I ran a small parser check with [Relay’s pinned TypeScript 5.9.3](../package.json). Each pair below becomes identical after deleting whitespace. I parsed each as TSX with `createSourceFile` at target Latest, recursively comparing `getChildren` node kinds and leaf `getText` values, using full text for JSX text nodes. All samples parsed. This is a sanity check for the policy, separate from the large-change measurements.

| Pair | Syntax comparison |
| --- | --- |
| Operator spacing and leading indentation, two controls | Both equal |
| A newline after `return`, a space inside JSX text, a space in a tagged template, `a + ++b` versus `a++ + b`, and `'use client'` versus `'useclient'` | All five different |
| `// @ts-ignore` versus `// @ts- ignore` above `f()` | Equal, but semantic diagnostics changed from none to TS2304 for the missing name |

Preserve comments, directive placement and line-sensitive syntax separately. See [TypeScript suppression comments](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-9.html#ts-ignore-or-ts-expect-error) and [ECMAScript line terminators](https://tc39.es/ecma262/multipage/ecmascript-language-lexical-grammar.html#sec-line-terminators).

## What the studies support

| Question | Evidence and limits | Implication for Relay |
| --- | --- | --- |
| Does order matter? | In [First Come First Served](https://arxiv.org/abs/2208.04259), 106 participants reviewed two seeded defects. The odds of spotting the corner case were 64% lower when its file appeared last. The missing `break` showed no such effect. | Give consequential exceptions an early position. The study does not establish one optimal order. |
| Does splitting changes improve review? | In [The effects of change decomposition on code review](https://arxiv.org/abs/1805.10978), 28 developers reported fewer false positives and sought more context with decomposed changes. The authors found no detectable gain in defect counts or understanding the rationale. | Keep the surrounding file and related changes one action away. Measure missed defects separately from reading time. |
| Can static analysis recover related edits? | [ClusterChanges](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/barnett2015hdh.pdf) linked changed regions through definitions and uses and common enclosing methods. The authors excluded shared calls to unchanged framework APIs to avoid spurious links. They analyzed C# in 1,000 Office changesets and interviewed 20 developers. | Start with changed symbols. Two components calling `useState` is weak evidence. Test the grouping on TSX independently. |
| Can a reviewer check many similar edits together? | [Critics](https://tianyi-zhang.github.io/files/icse2015-critics.pdf) used editable syntax templates with control and data context to find similar changes and inconsistencies. In a 12-student lab study, participants answered targeted questions faster and more accurately. The tool was more useful on large scattered edits. | Show an example and the differences among matches. Surface exceptions first. The study tested interactive queries, so automatic folding needs its own evaluation. |

## Interfaces and implementations worth comparing

- [Linear Guides](https://linear.app/docs/reviews#guides) separates core work from supporting changes and links each section back to the diff. Try the same switch between guided navigation and files while preserving the current line.
- [PullApprove Review](https://www.pullapprove.com/review/) batches similar hunks across files and offers automatic approval rules. Borrow the batch preview. Keep any decision to mark a batch reviewed explicit and local.
- [RefactoringMiner](https://github.com/tsantalis/RefactoringMiner/blob/master/documentation/api.md) supports one-to-many and many-to-one syntax mappings for Java. Use that model for component splits. TypeScript matching quality needs independent testing.
- [SemanticDiff](https://semanticdiff.com/docs/understand-diff/moved-code/) pairs the two ends of a move and can compare the destination with its original. Use this to expose edits inside a move before considering it for compression.
- [GitHub](https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/reviewing-proposed-changes-in-a-pull-request) clears Viewed when a file changes. Use this as a conservative fallback when an agent edits the checkout and old review decisions cannot be matched reliably.
- [sem-jiff](https://github.com/plannotator/sem-jiff) exposes semantic operations and folds with a matching patch for TypeScript and TSX. Its maintainers describe withdrawing labels after blind testing. Compare its outputs on fixtures before adopting a new runtime or depending on its patch coordinates.

These are documented product behaviors and project reports. None of these sources establishes how much of an agent-written Next.js change can be folded safely.
