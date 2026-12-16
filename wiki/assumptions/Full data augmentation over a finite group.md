---
type: assumption
summary: "The network is trained with full data augmentation over a finite group: every training input is replaced by its whole orbit of transformed inputs, with the labels transformed along, and training draws from this augmented set."
axis: data
source: "[[gerken2024emergent]]"
locator: "Section 4, Equation (10)"
review: draft
---

Let a finite group `G` act on the inputs through a representation and on the labels through a representation, and let the training set be the original examples together with every transform of every example by every element of the group, as in the orbit of each example under the group. Training draws its minibatches from this augmented set; in stochastic gradient descent each minibatch is a draw from the augmented training set rather than from the original one. Every training example therefore has the full orbit of its input in the training set, and no random subsample of the group's elements is drawn per example.

```quote
Instead of using the original training set $\mathcal{T}$, we use a set which is augmented by all elements of the group orbit, i.e. [...] In stochastic gradient descent, we randomly draw a minibatch from this augmented training set to estimate the gradient of the loss.
```

> [!notation]
> - $G$ — the finite group whose action the training set is closed under.
> - $\mathcal{T}$ — the training set: the original examples and, under full augmentation, their whole orbits.

## Remarks

- The condition is on the training data, not on the model: it says nothing about the architecture, which may carry no symmetry at all. [[Training without data augmentation]] is its negation, and [[Label-invariant augmentation]] states the related condition on the label law that makes a transformation preserve the task.
- The source's Theorem 5.3 assumes augmentation over the whole finite group. A continuous group can only be augmented through a finite subgroup, which the source treats separately through a discretization bound (Lemma 6.2), and drawing a random group element per example instead of the whole orbit is a weaker condition the source does not control.