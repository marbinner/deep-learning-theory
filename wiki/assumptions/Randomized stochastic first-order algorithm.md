---
type: assumption
summary: The optimizer may be randomized and accesses the objective only through a stochastic first-order oracle in adaptive batches of at most K points per round.
axis: algorithm
source: "[[arjevani2023lower]]"
locator: "Section 2, Eqs. (5)-(6)"
review: draft
---

A **randomized stochastic first-order algorithm** draws a random seed $\omega$ once and, at each round, chooses a batch of $Q$ points from the previous oracle responses and the seed. It observes only the stochastic first-order oracle response at those points. The stochastic oracle is unbiased and has bounded variance ([[Bounded variance of the stochastic gradient]]) or also satisfies [[Mean-squared smoothness of the stochastic gradient]]; the algorithm never observes the exact full gradient of the objective.

```quote
We define $\mathcal{A}_{\textnormal{{rand}}}(K)$ to be the class of all algorithms
that follow the protocol (6) with $K$ batch
queries per round.
```

> [!notation]
> - $Q$ — the number of simultaneous points queried in one round, sharing a single draw of the oracle's randomness. The source writes `K`.
> - $\omega$ — the random seed drawn once at the start of the algorithm. The source writes `r`.

## Remarks

- The source writes the objective `F` and the exact function value `F(x)` is also returned by its oracle, which is a weaker assumption than in typical lower and upper bounds for stochastic optimization ([[arjevani2023lower]], Section 2). The bounds hold for every $Q \ge 1$; the case $Q=1$ is the classical stochastic first-order protocol.
- The lower bounds of [[arjevani2023lower]] apply to this whole class, including deterministic methods as a special case, and are stated in terms of the distributional complexity of the oracle class. They do not assume the algorithm is gradient descent or has a fixed step size.
