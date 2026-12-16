---
type: assumption
summary: "Synthetic regression tasks share low-dimensional linear features drawn from a finite set, with a task sequence that alternates between two such features."
axis: [data, target]
source: "[[zhang2022feature]]"
locator: "Sections 4.1 and 4.2"
review: draft
---

The synthetic task set has regression tasks on a low-dimensional linear manifold whose shared low-level feature is linear and drawn from a finite set; the task sequence alternates between two such features, so that odd-numbered tasks share the first feature and even-numbered tasks share the second.

```quote
We create a sequence of tasks by sampling from $\mathcal{T}$, letting $h$ alternate between $h_{1}$ and $h_{2}$ (shown in Figure 4), such that tasks $T_{1},T_{3},...$ have $h=h_{1}$, while tasks $T_{2},T_{4},...$ have $h=h_{2}$.
```

## Remarks

The source defines each shared feature as a linear map with matrix weights and samples each task from a distribution over a random linear manifold, a shared feature and a task-specific function; the full construction is in Section 4.1 and Appendix B.1.
