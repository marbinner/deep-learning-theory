---
type: assumption
summary: Each SGD step uses one new sequence, and the learning rate is at most a small constant over d log d and at least a fixed negative power of the token dimension d.
axis: algorithm
source: "[[xu2026highdimensional]]"
locator: "Eq. (7) and Theorem 2"
implies: ["[[One-pass SGD]]"]
review: draft
---

Training is stochastic gradient descent in which every step draws one new sequence of tokens and uses it once. The learning rate satisfies $\eta\leq c_0/(d\log d)$ with a small constant $c_0>0$, and $\eta=\Omega(d^{-\iota})$ for some $\iota>0$, where $d$ is the token dimension.

```quote
the learning rate scales such that $\alpha_{d}\leq c_{0}(d\log d)^{-1}$ and $\alpha_{d}=\Omega(d^{-\iota})$ for some constants $c_{0}>0$ small enough and $\iota>0$, then the empirical SGD trajectory satisfies:
```

> [!notation]
> - $c_0$ — a small positive constant that does not depend on $d$.
> - $\iota$ — a positive exponent.

## Remarks

- The moments of the attention matrices move by an amount of order $\eta/d$ in a step. An interval of rescaled time of length one therefore takes about $d/\eta$ steps, which is at least of order $d^2\log d$.
- The simulations of the source use batches of 512 sequences and a fixed learning rate at $d=400$.
