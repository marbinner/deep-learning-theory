---
type: assumption
summary: The task is solved by composing a fixed number of discrete subroutines, and changing any one of them changes each of the first tokens of the answer.
axis: target
source: "[[bachmann2024pitfalls]]"
locator: "Proposition 3, Section 4.4"
review: draft
---

A task has **sensitive leading tokens** when it is solved by composing $q$ subroutines, each chosen from a finite set $\mathcal{C}$ of discrete-output candidate subroutines, and the first $c$ tokens of its answer are each completely altered if any one of the $q$ subroutines is altered. Such a task requires lookahead: the first token of the answer is a function of the whole composition, so it cannot be read off any proper prefix of the answer.

```quote
Let $\mathcal{C}$ be a set of discrete-output candidate subroutines.
Consider learning a task such that (i) it requires composing some $l$ subroutines from $\mathcal{C}$, (ii) the $k$ leading response tokens are sensitive in that even if one subroutine is altered, the first $k$ tokens are each completely altered.
```

> [!notation]
> - $q$ — the number of subroutines that the task composes.
> - $c$ — the number of leading answer tokens that are sensitive to the composition.
> - $\mathcal{C}$ — the finite set of candidate subroutines that the answer is composed from.

## Remarks

- The source writes the number of subroutines as `l` and the candidate set as `C`; this note writes them $q$ and $\mathcal{C}$, because $l$ is the layer index of this wiki.
- The condition is about the task and not about the model: it says that the answer's leading tokens depend on a composition of subroutines, which is what makes the task one that needs a plan.
- [[Path-star graph path-finding]] is an instance: the answer is the path, and the subroutines are the steps that find the previous node in the adjacency list, so the first node is altered if any step is.
- The source states it as the hypothesis of Proposition 3 and lists in Remark 1 the corner cases in which the leading token becomes learnable anyway: a prior from pretraining that favours the right subroutines, a graph or a training set small enough to memorize, and a short composition.
