---
type: assumption
summary: An augmentation changes an input without changing its conditional label distribution.
axis: target
source: "[[yang2022sample]]"
locator: "Definition 1"
review: draft
---

Let $P(y\mid x)$ be the conditional distribution of the label $y$ given an input $x$, and let $A(x)$ be an augmented version of $x$. The augmentation is **label invariant** when it leaves the conditional label law unchanged:

$$P(y\mid x)=P(y\mid A(x)).$$

In the finite-data formulation used by [[yang2022sample]], each original sample receives a number of such augmented copies while its label is kept unchanged.

```quote
Definition 1 (Label Invariant Augmentation). For any sample $\mathbf{x}\in\mathcal{X}$, we say $A(\mathbf{x})\in\mathcal{X}$ is a label invariant augmentation if and only if $P(y|\mathbf{x})=P(y|A(\mathbf{x}))$.
```

> [!notation]
> - $P(y\mid x)$ — the conditional distribution of the label $y$ given the input $x$.
> - $A(x)$ — an augmented version of the input $x$.
> - $\alpha$ — the number of augmented copies generated for each original sample.

## Remarks

- The condition is on the conditional label distribution, not on the input itself: an augmentation may change features while preserving the task-relevant label law.
- [[yang2022sample]] relaxes this condition in Section 5 to augmentations whose labels are misspecified and uses a finite consistency penalty rather than the exact constrained formulation.
- A group augmentation that acts only on the input and leaves the label fixed satisfies the condition when the joint law of input and label is invariant under the group action; the paper's condition is stated directly for the conditional label distribution.