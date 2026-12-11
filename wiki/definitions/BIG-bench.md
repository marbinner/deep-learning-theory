---
type: definition
kind: object
family: benchmark
summary: A benchmark of 204 language tasks, contributed by 450 authors, that measures how language models do on tasks believed to be beyond the capabilities of current models.
source: "[[srivastava2023beyond]]"
locator: "Abstract and Section 2"
measures: How well language models do, without task-specific fine-tuning, on a diverse set of difficult text tasks, in order to quantify and extrapolate their capabilities as scale grows.
domain: [knowledge, reasoning, mathematics, code, language, multilingual, safety, other]
metric: Each task has one preferred metric chosen by its authors, such as exact string match, multiple-choice grade, Brier score or expected calibration error, and aggregate scores normalize it to a 0-100 scale.
items: 204
review: draft
---

**BIG-bench** (the Beyond the Imitation Game benchmark) is a benchmark of 204 language tasks, contributed by 450 authors across 132 institutions, that is designed to measure how language models do on tasks believed to be beyond the capabilities of current models and to extrapolate their capabilities as models grow. About 80% of the tasks are JSON tasks, defined by a list of examples that pair an input with a target, and about 20% are programmatic tasks, written in Python, that may query the model over several rounds. The authors of a task choose one preferred metric and a low and a high score for it, and aggregate performance is the average over tasks of that metric rescaled so that the low score is 0 and the high score is 100. A curated subset of 24 JSON tasks is BIG-bench Lite.

```quote
To address this challenge, we introduce the Beyond the Imitation Game benchmark (BIG-bench). BIG-bench currently consists of 204 tasks, contributed by 450 authors across 132 institutions. Task topics are diverse, drawing problems from linguistics, childhood development, math, common-sense reasoning, biology, physics, social bias, software development, and beyond. BIG-bench focuses on tasks that are believed to be beyond the capabilities of current language models.
```

## Remarks

- The abstract gives 204 tasks, while Section 2 describes "a set of 204 or more language tasks" and says that BIG-bench continues to accept tasks on a rolling basis; the count is therefore that of the version the paper analyses and not a fixed size.
- The paper states that BIG-bench is designed for evaluating pure language models and "has limits to cover multi-modal capabilities".
