---
type: paper
title: "On First-Order Meta-Learning Algorithms"
authors: [Alex Nichol, Joshua Achiam, John Schulman]
year: 2018
venue: arXiv preprint
arxiv: "1803.02999"
summary: "Introduces Reptile, a first-order meta-learning algorithm, and analyses the meta-gradients of first-order MAML and Reptile to leading order, in terms of the task loss and within-task generalization."
review: draft
---

## What it shows

> [!notation]
> - $\alpha$ — the step size of the inner loop, the gradient step on one task.

- Formalizes the meta-objective of learning an initialization: minimize the expected task loss after $k$ updates, with the inner loop on train samples and the loss on test samples (Section 2, Eqs. (1) and (2)).
- Shows that first-order MAML replaces the Jacobian of the update operator by the identity, so its meta-gradient is the gradient of the task loss at the post-update parameters (Section 2).
- Introduces Reptile: sample a task, run $k$ steps of SGD or Adam on it, and move the initialization towards the trained parameters (Section 3, Algorithm 1).
- Derives the leading-order Taylor expansion of the MAML, first-order MAML and Reptile meta-gradients: each is a combination of the gradient of the expected task loss and a term that increases the inner product between the gradients of different minibatches of the same task (Section 5.1, Eqs. (33) to (35), (37) to (41)).

- Gives an informal argument that Reptile converges towards a point close to the manifold of optimal parameters of every training task (Section 5.2).
- Reports on Omniglot and MiniImagenet that MAML, first-order MAML and Reptile perform similarly, and that using only the first inner-loop gradient is ineffective while more inner-loop minibatches improve every method (Section 6).

## Limits

The analysis of Section 5.1 is a Taylor expansion to leading order in the inner step size times the number of steps, and the source says it holds for small $\alpha k$; it explains what the algorithms optimize for, and is not a convergence or generalization guarantee. The argument of Section 5.2 the source calls informal.
