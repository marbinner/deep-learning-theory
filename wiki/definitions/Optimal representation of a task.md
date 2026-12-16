---
type: definition
kind: object
summary: The minimal sufficient statistic of the input with respect to the label of a downstream task.
source: "[[tian2020what]]"
locator: "Definition 3"
review: draft
---

For a task $\mathcal{T}$ that predicts a label $y$ from an input $x$, the **optimal representation of the task** is the minimal sufficient statistic of $x$ with respect to $y$: a representation $z^\star$ of $x$ from which $y$ can be predicted as accurately as from $x$, and which contains no information about $x$ other than what is needed for $y$.

```quote
(Optimal Representation of a Task) For a task $\mathcal{T}$ whose goal is to predict a semantic label $\mathbf{y}$ from the input data $\mathbf{x}$, the optimal representation $\mathbf{z}^{*}$ encoded from $\mathbf{x}$ is the minimal sufficient statistic with respect to $\mathbf{y}$.
```

> [!notation]
> - $\mathcal{T}$ — the downstream task.
> - $z$ — a representation of the input; $z^\star$ is the optimal representation. The source writes it `z^{*}`.

## Remarks

- The definition makes precise what a representation must retain for a particular task: all the information about $y$ that is in $x$, and nothing else, which the source connects to generalization (Section 3.1) and sample complexity (Introduction).
- In the source's InfoMin analysis, the optimal representation of a task is the object against which views are judged; [[InfoMin views preserve task information while minimizing mutual information]] states the views that yield it when the downstream task is known.
