---
type: assumption
axis: data
summary: The stored patterns of a binary associative memory are drawn at random, each entry independently plus or minus one with equal probability.
source: "[[krotov2016dense]]"
locator: "Section 2"
review: draft
---

The stored memory patterns $\xi_1, \dots, \xi_P$ of a [[Hopfield network (definition)|Hopfield network]] are random: every entry of every pattern is independently $+1$ or $-1$ with probability one half, so the patterns are uncorrelated with one another in expectation and no pattern is special.

```quote
Consider the case of random patterns, so that each element of the memories is equal to $\pm 1$ with equal probability.
```

## Remarks

- The source uses this condition for its capacity calculation, where it makes the cross-talk between memories a sum of independent random variables. It is not part of the definition of the network: a Hopfield network may store patterns that were chosen, and correlated patterns are a separate and harder case.
- The condition is on the data, not on the dynamics: it fixes what is stored and says nothing about how the state is updated.
