---
type: assumption
summary: For each context length, the learner picks, among the transformers that reproduce the target exactly on every input up to half that length, one whose regularizer is within one over the length of the smallest possible.
axis: algorithm
source: "[[huang2025formal]]"
locator: "Definition 6"
review: draft
---

For each context length $n$, the learner considers the transformers of context length $n$ that reproduce the target function exactly on every input of length at most $n/2$, at every offset. Among them it picks one whose regularizer is at most $1/n$ above the infimum of the regularizer over them. This gives a sequence of transformers, one for each context length, trained on longer and longer inputs.

```quote
Define $U_{n}$ as the set of $T\in\Theta_{n}$ matching the behavior of $f$ on all inputs of length $\leq\frac{n}{2}$. Then choose $T_{n}\in U_{n}$ such that
```

## Remarks

- The procedure is an idealization of training: it sees every input up to the training length, fits all of them exactly, and minimizes a regularizer instead of running gradient descent. The slack of $1/n$ is there because the infimum need not be attained.
- The source tests at twice the training length and notes that its analysis works whenever the training length grows without bound.
