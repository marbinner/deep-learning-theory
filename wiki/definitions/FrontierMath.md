---
type: definition
kind: object
family: benchmark
summary: "A benchmark of hundreds of original, unpublished, automatically verifiable research-level mathematics problems."
source: "[[glazer2024frontiermath]]"
locator: "Section 1"
measures: "How well a model solves original research-level mathematics problems, which the paper presents as a testbed that quantifies progress toward expert-level mathematical ability."
domain: mathematics
metric: "The fraction of problems solved: the model submits code that computes and saves its answer as a Python object, and a per-problem verification script checks it, by exact match for a unique integer, by SymPy simplification for a unique symbolic real answer, or by a custom script otherwise."
review: draft
---

**FrontierMath** is a benchmark of original, exceptionally challenging mathematics problems, written in collaboration with over 60 mathematicians and covering most branches of modern mathematics. Each problem has a definitive answer that a program can check: the evaluated model submits code that computes and saves its answer as a Python object, and a per-problem verification script compares the submitted answer with the actual one, by exact match when the answer is a unique integer, by SymPy simplification when it is a unique symbolic real answer, and by a custom script otherwise. The problems are new and previously unpublished, and each was blind peer reviewed by at least one expert mathematician. The paper reports that six leading language models solved under 2% of the problems.

```quote
To address these limitations, we introduce FrontierMath, a benchmark of original, exceptionally challenging mathematical problems created in collaboration with over 60 mathematicians from leading institutions. FrontierMath addresses data contamination concerns by featuring exclusively new, previously unpublished problems. It enables scalable evaluation through automated verification that provides rapid, reproducible assessment.
```

## Remarks

- The paper describes the benchmark as one of "hundreds" of problems ([[glazer2024frontiermath]], Abstract) and does not state how many problems it contains, so the entry leaves `items` empty.
- The paper excludes problems that require a proof or open-ended exploration, because their answers cannot be checked automatically ([[glazer2024frontiermath]], Sections 2.2 and 7).
- The evaluation framework lets the model run Python code and see its output, and gives it a token limit of 10,000 ([[glazer2024frontiermath]], Section 4.1).
