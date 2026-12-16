---
type: definition
kind: quantity
title: "Cover@tau"
summary: "The fraction of tasks whose per-trial success probability is at least a reliability threshold tau."
source: "[[dragoi2025beyond]]"
locator: "Section 4, Definition 2"
review: draft
---

**Cover@tau** is the fraction of tasks $i=1,\dots,M$ whose per-trial success probability $s_i\in[0,1]$ is at least a threshold $\tau\in[0,1]$:

$$G(\tau)=\frac{1}{M}\sum_{i=1}^M \mathbf{1}\{s_i\geq\tau\}.$$

```quote
For any threshold $\tau\in[0,1]$, define $$G(\tau)=\frac{1}{T}\sum_{i=1}^{T}\mathbf{1}\{p_{i}\geq\tau\},$$ i.e. the fraction of tasks that can be solved with per-trial success probability at least $\tau$.
```

> [!notation]
> - $\tau$ — the reliability threshold: the minimum per-trial success probability a task must reach.
> - $M$ — the number of tasks in the evaluation set.
> - $s_i$ — the per-trial success probability of task $i$.
> - $G(\tau)$ — the fraction of tasks with per-trial success probability at least $\tau$, the Cover@tau curve.

## Remarks

- The source writes the number of tasks as `T` and the per-trial success probability of task $i$ as `p_i`; this note writes $M$ because $m$ is the wiki's width and $s_i$ because $p$ is the wiki's number of parameters.
- The source assumes i.i.d. trials within a task when it defines the per-trial success probability (Section 3). A task with $s_i\ge\tau$ is the task the source counts as solved with reliability at least $\tau$ (Section 4).
