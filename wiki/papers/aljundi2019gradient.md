---
type: paper
title: "Gradient based sample selection for online continual learning"
authors: [Rahaf Aljundi, Min Lin, Baptiste Goujaud, Yoshua Bengio]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1903.08671"
summary: Formulates replay-buffer sample selection for online continual learning as constraint reduction, shows it amounts to maximizing the diversity of the buffer's gradients, and matches task-boundary methods without them.
review: draft
---

## What it shows

- In the online setting, where examples arrive one at a time from a non-stationary stream with no task boundaries and no i.i.d. assumption, the goal of not increasing the loss on previous examples is written as constraints in gradient space: the gradient of the current example has a non-negative inner product with the gradient of every previous example (Section 3.1, Equations 1 and 2).
- Selecting which examples a buffer of $M$ slots keeps is then a constraint-reduction problem: the buffer should approximate the feasible region of the original constraints, measured by the solid angle they form, and a surrogate that maximizes the diversity of the gradients in the buffer follows from it (Section 3.2 and 3.3, Equations 5-9).
- On disjoint MNIST, permuted MNIST and disjoint CIFAR-10 streamed online with a shared head, the gradient-based selections beat random selection on disjoint MNIST at every buffer size tried, and under imbalanced streams improve on reservoir sampling by up to 15% on average; against the task-boundary methods GEM and iCaRL the paper reports that its method performs similarly while using less information (Section 4, Tables 1-4 and Figure 4).
- Random selection forgets the older tasks at the cost of the more recent ones: on disjoint CIFAR-10 its buffer at the end of the stream holds 24 samples from each of the first three tasks against 127 and 849 from the last two, and its accuracy on the early tasks is near zero (Section 4.2).
- Under imbalanced streams in which one task has an order of magnitude more examples than the rest, reservoir sampling loses the under-represented tasks, while the gradient-based selections improve on it by up to 15% on average (Section 4.3, Table 4).

## Limits

The paper is empirical. The authors say the accuracies reported in the tables "might appear lower than state of the art numbers" and attribute this to the strict online setting — the shared head and, more importantly, no information of the task boundary — while all previous works assume task boundaries. The equivalence between the solid-angle objective and its surrogate is checked numerically on randomly sampled vectors, not proved, and the greedy variant is heuristic. The constraints of Equation 2 are assumed feasible, which the paper argues holds except with outliers.

> [!notation]
> - $M$ — the number of examples the replay buffer keeps: its memory budget, in slots.
