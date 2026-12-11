---
type: definition
kind: object
family: benchmark
summary: "A benchmark of abstract grid-transformation tasks on which a test-taker must infer the rule from a few demonstrations and construct the output grid for each test input."
source: "[[chollet2019measure]]"
locator: "Section III.1.1"
measures: "How well a test-taker generalizes to tasks it has not seen: the paper presents a high score as a measure of developer-aware generalization, a human-like form of general fluid intelligence, rather than of task-specific skill."
domain: reasoning
metric: The fraction of evaluation tasks solved, where a task counts as solved only if every test example is answered exactly, within three trials per example.
items: 1000
review: draft
---

**ARC-AGI** is the Abstraction and Reasoning Corpus (ARC), a benchmark of abstract grid-transformation tasks. Each task gives a few demonstration pairs of an input grid and its output grid, 3.3 on average, and generally one test input grid; the test-taker must construct the output grid for each test input from scratch, deciding its height, its width and its symbols. A grid is between $1 \times 1$ and $30 \times 30$ and holds one of ten symbols. The paper defines the benchmark with 1,000 tasks: 400 in the training set and 600 in the evaluation set, of which 400 are public and 200 private, and no task is in both sets. A task counts as solved only if every test example is answered exactly, within three trials per example, and the score is the fraction of evaluation tasks solved. The benchmark is meant to measure developer-aware generalization to tasks assumed unknown to the developer of the test-taker, and it assumes only priors close to innate human Core Knowledge.

```quote
ARC can be seen as a general artificial intelligence benchmark, as a program synthesis benchmark, or as a psychometric intelligence test. [...] ARC comprises a training set and an evaluation set. The training set features 400 tasks, while the evaluation set features 600 tasks. The evaluation set is further split into a public evaluation set (400 tasks) and a private evaluation set (200 tasks). All tasks are unique, and the set of test tasks and the set of training tasks are disjoint.
```

## Remarks

- The 2019 source introduces the benchmark as the Abstraction and Reasoning Corpus (ARC) and does not use the name ARC-AGI; the later technical report calls it the Abstraction and Reasoning Corpus for Artificial General Intelligence (ARC-AGI) ([[chollet2025arc]], Abstract).
- The released dataset is described differently by the later technical report: 400 public training tasks, 400 public evaluation tasks, a private evaluation set of 100 tasks, and a 100-task semi-private evaluation set added in mid-2024 ([[chollet2025arc]], Section 1.1).
- The paper suggests that, for a researcher setting out to solve it, ARC is perhaps best understood as a program-synthesis benchmark: the demonstration pairs specify the transformation, and the test-taker writes the output grid from nothing, so that its height and its width are part of the answer.
- The source reports the weaknesses of the benchmark: generalization is not quantified, test validity is not established, 1,000 tasks may be too few and too little diverse, the binary format is close-ended, and it is unclear whether the Core Knowledge priors are correctly captured (Section III.2).
