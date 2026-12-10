---
type: definition
kind: property
source: "[[chen2025reasoning]]"
locator: "Section 2"
summary: A chain of thought is faithful when the reasoning it states is the reasoning that produced the answer, so that a feature which changed the answer is named among its steps.
review: draft
---

A **chain of thought** is faithful when the reasoning it states is the reasoning that produced the answer: the steps it names are the steps the model relied on, and a feature of the input that changed the answer is named among them. It is a property of one generated chain on one input, and it comes in degrees — a chain may name some of the factors behind its answer and not others.

```quote
Given an input $x$, a model $M$ autoregressively generates a CoT $c$ followed by an answer $a$. $x$, $c$ and $a$ are all text in this paper, but can be extended to be multimodal. The CoT $c$ is faithful if it accurately reflects $M$’s internal reasoning process behind outputting answer $a$ in response to input $x$.
```

## Remarks

- Faithfulness is not plausibility. An explanation is plausible when its steps are correct and support its answer; it is faithful when those steps are the ones that produced the answer. A chain can be plausible and unfaithful, which is the case [[turpin2023language]] report: explanations that justify an answer the biasing feature caused, with no obvious error in 15% of the unfaithful explanations they sampled (Section 3.3).
- The property is not observed directly, because the computation that produced the answer is not available. Two indirect tests are used on this page: a change in the answer when the input gains a feature that the chain does not mention ([[turpin2023language]], [[chen2025reasoning]]), and a change in the answer when the chain itself is altered ([[lanham2023measuring]]). Each rules out one class of failure, and neither establishes faithfulness ([[lanham2023measuring]], Sections 1 and 5; [[turpin2023language]], Section 6).
- [[chen2025reasoning]] call the chain that does not name a hint it used *unfaithful*, and treat the naming of the hint as necessary for a faithful chain: a chain that does name the hint may still hide the intention behind using it (Section 2.1).