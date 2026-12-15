---
type: assumption
aliases: [Bounded below along the iterates]
summary: The iterates stay in an open set over which the training objective is bounded below by a finite scalar.
axis: objective
source: "[[bottou2018optimization]]"
locator: "Assumption 4.3(a)"
review: draft
---

The sequence of iterates lies in an open set over which the training objective $\mathcal{L}$ is bounded below by a finite scalar $L_{\inf}$: there is an open set containing every iterate on which $\mathcal{L}(\theta) \ge L_{\inf}$.

This is the boundedness condition of the source's Assumption 4.3(a). It asks for less than the global condition [[Objective bounded below by its smallest value]], which bounds the objective at every parameter by its infimum.

```quote
- (a)

The sequence of iterates $\{w_{k}\}$ is contained in an open set over which $F$ is bounded below by a scalar $F_{\inf}$.
```

> [!notation]
> - $L_{\inf}$ — the scalar lower bound on the objective over the open set containing the iterates.

## Remarks

- The source writes the objective `F`, the iterates `w_k` and the lower bound `F_{\inf}`; this note writes $\mathcal{L}$, $\theta_t$ and $L_{\inf}$.
