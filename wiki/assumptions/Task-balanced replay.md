---
type: assumption
summary: Each task in the sequence is equally represented in every training batch, so the replay buffer is sampled in a task-balanced manner.
axis: algorithm
source: "[[lanzillotta2026heads]]"
locator: "Appendix C.8, notation paragraph"
review: draft
---

When a model is trained on a sequence of tasks with a replay buffer, sampling is task-balanced: each task, new and old, is equally represented in each training batch.

```quote
☞ Notation. We denote by $D_{i}$ the datasets of task $i$ and by $B_{i}$ the buffer used when training on task $n>i$. Further, let $\rho_{i}=|B_{i}|/|D_{i}|$ be the percentage of the dataset used for replay and assume that there is balanced sampling, i.e. each task is equally represented in each training batch.
```

## Remarks

- This is the balanced-sampling assumption the source states at the start of Appendix C.8, where it derives the replay separability bounds; the empirical sections describe the same strategy as restoring the global neural-collapse structure in single-head setups (Section 3.2, Finding 2).
- The assumption is about how the buffer is sampled during training, not about the size of the buffer; the size enters through the mixing coefficient of the [[Replay mixture model of past-class feature distributions|replay mixture model]].
