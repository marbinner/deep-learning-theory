---
type: assumption
summary: The number of training samples and the hidden width go to infinity together with their ratio converging to a finite positive constant, while the number of gating units and hidden layers stays fixed.
axis: regime
source: "[[li2022globally]]"
locator: "Section 3"
review: draft
---

The number of training samples $n$ and the hidden width $m$ go to infinity together, with their ratio $n/m$ converging to a finite positive constant, while the number of gating units $M$ and the number of hidden layers stay fixed. This is the finite-width thermodynamic limit in which the source computes the posterior statistics of a gated deep linear network; it writes the sample size as `P` and the hidden width as `N`.

```quote
We now address the finite width thermodynamic limit, where $P,N\rightarrow\infty$
but $P/N\sim\mathcal{O}(1)$, $M,L\sim\mathcal{O}(1)$.
```

> [!notation]
> - $M$ — the number of gating units of the network.

## Remarks

- The source writes the ratio condition as `P/N ~ O(1)` and also uses the finite ratio `\alpha = P/N` in the saddle-point equations of Appendix A.
- This condition says that width and sample size are both large and of the same order; it differs from the infinite-width limit with the sample fixed and from the regime with more parameters than samples, which says nothing about the ratio of width to samples.
