---
type: definition
kind: object
family: benchmark
aliases: [BBH]
summary: "A benchmark of the 23 BIG-Bench tasks on which no model evaluated in the BIG-Bench paper outperformed the average human rater, with 6,511 evaluation examples."
source: "[[suzgun2023challenging]]"
locator: "Section 2"
built-from: "[[BIG-bench]]"
measures: "Whether a model can answer tasks on which prior language models fell short of the average human rater, many of which need multi-step reasoning."
domain: [reasoning, language, knowledge, multilingual]
metric: "Exact-match accuracy of the generated answer against the gold label; the multiple-choice options are given in the prompt and the answer is generated, not chosen by ranking the options."
items: 6511
review: draft
---

**BIG-Bench Hard** (BBH) is a benchmark of 23 tasks of [[BIG-bench]], 27 subtasks in all, chosen because no language model evaluated in the BIG-Bench paper outperformed the average human rater on them. Twelve of the tasks are natural-language tasks and eleven are algorithmic. It has 6,511 evaluation examples: a random 250 for each subtask except Causal Judgement, Penguins in a Table and Snarks, which keep all 187, 146 and 178 of their available test examples. An answer is scored by exact match against the gold label; on a multiple-choice task all the options are given in the prompt and the model generates an answer, rather than each option being appended and ranked by its likelihood.

```quote
In this paper, we curate BIG-Bench Hard (BBH), a subset of 23 particularly challenging BIG-Bench tasks (27 subtasks) for which no prior result from Srivastava et al. (2022) has outperformed the average human-rater score. [...] Hence, there are 6,511 evaluation examples in the benchmark in total.
```

## Remarks

- The 23 tasks are Boolean Expressions, Causal Judgment, Date Understanding, Disambiguation QA, Dyck Languages, Formal Fallacies Syllogisms Negation, Geometric Shapes, Hyperbaton, Logical Deduction, Movie Recommendation, Multi-Step Arithmetic, Navigate, Object Counting, Penguins in a Table, Reasoning about Colored Objects, Ruin Names, Salient Translation Error Detection, Snarks, Sports Understanding, Temporal Sequences, Tracking Shuffled Objects, Web of Lies and Word Sorting (Appendix A). Logical Deduction and Tracking Shuffled Objects have three subtasks each, which gives the 27.
- The tasks were filtered from the 209 tasks of BIG-Bench by five criteria: at most three subtasks, at least 103 examples, a reported human-rater baseline, multiple-choice or exact-match scoring, and a best reported model below the average human rater. The first four leave 78 tasks; on 36 of those no prior model beats the average human rater, and 13 of the 36 were set aside as outside the scope of the paper, which leaves the 23 (Table 1, Appendix D).
- The paper evaluates answer-only prompting and chain-of-thought prompting, with three hand-written chain-of-thought exemplars per task and greedy decoding. It reports that including instructions and answer options in the prompt made [[PaLM|PaLM 540B]]'s answer-only result 1.4% better than the result reported in the BIG-Bench paper (Section 4.1).
