---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 2,294 task instances of real GitHub issues from 12 popular Python repositories, in which a language model edits the codebase to resolve an issue and pass the repository's tests."
source: "[[jimenez2024swebench]]"
locator: "Section 2"
measures: "How well a language model resolves real-world software engineering tasks: given the text of an issue and the codebase it was submitted to, generate a patch that resolves the issue and passes the repository's unit and system tests."
domain: code
metric: "The percentage of task instances resolved: the generated patch is applied to the codebase and the unit and system tests of the task are run, and the instance counts as resolved when the patch applies and all fail-to-pass and pass-to-pass tests pass."
items: 2294
review: draft
---

**SWE-bench** is a benchmark of 2,294 task instances of real-world software engineering, drawn from merged pull requests of 12 popular open-source Python repositories that resolve a GitHub issue and change test files. Each task instance gives the model the text of an issue and a complete codebase, and asks it to generate a patch that edits the codebase to resolve the issue. The patch is applied to the codebase and the repository's unit and system tests are run; the metric is the percentage of task instances for which the patch applies successfully and all the fail-to-pass and pass-to-pass tests pass. The benchmark's task instances are large: issue descriptions average 195 words and codebases average 3,010 non-test files, and the reference pull requests edit on average 1.7 files, 3 functions and 32.8 lines.

```quote
SWE-bench is a benchmark featuring GitHub issues from popular repositories that report bugs or request new features, and pull requests that make changes to the repository to resolve these issues. The task is to generate a pull request that addresses a given issue and passes tests related to the issue. [...] To evaluate a proposed solution, we apply the generated patch, using unix's patch program, to the codebase and then execute the unit and system tests associated with the task instance. If the patch applies successfully and all of these tests pass we consider the proposed solution to have successfully resolved the issue. The metric for our benchmark is the percentage of task instances that are resolved.
```

## Remarks

- The paper reports the collection pipeline and the resulting counts: about 90,000 pull requests of the 12 repositories are filtered by attribute (merged, resolving an issue, changing test files) and then by execution (at least one fail-to-pass test, no installation or runtime errors) to the 2,294 task instances ([[jimenez2024swebench]], Section 2.1).
- SWE-bench Lite is a subset of 300 instances sampled to be more self-contained, with a focus on functional bug fixes, covering 11 of the 12 repositories ([[jimenez2024swebench]], Section 2.4). The `items` property is the count of the full benchmark.
- The paper also releases SWE-bench-train, 19,000 non-testing issue-pull-request pairs from 37 further repositories, used to fine-tune CodeLlama-Python into the SWE-Llama models; it is a training set and not part of the benchmark ([[jimenez2024swebench]], Section 3).
- The benchmark is Python-only and the repositories are all Python packages; the authors say they hope to apply the collection procedure to more programming languages and domains ([[jimenez2024swebench]], Section 7).
- The paper does not state any property of the leaderboard entries beyond what the evaluation gives each model, such as retrieval of files as context; the retrieval step is part of each evaluated system, not of the benchmark itself ([[jimenez2024swebench]], Section 4.1).
