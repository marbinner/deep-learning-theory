---
type: assumption
summary: The training run has K generators at its iterations, with K at most exp(p) for p discriminator parameters.
axis: algorithm
source: "[[arora2017generalization]]"
locator: "Corollary 3.1"
review: draft
---

The training has $K$ iterations with generators $G^{(1)}, \dots, G^{(K)}$ and the number of iterations satisfies $\log K \le p$, where $p$ is the number of parameters of the discriminator.

```quote
In the setting of Theorem 3.1, suppose $G^{(1)},G^{(2)},...,G^{(K)}$ ($\log K\ll d$) be the $K$ generators in the $K$ iterations of the training, and assume $\log K\leq p$.
```

> [!notation]
> - $G^{(t)}$ — the generator at iteration $t$, for $t=1,\dots,K$.

## Remarks

- The condition restricts the length of the algorithm's run relative to the discriminator capacity: at most $K \le \exp(p)$ iterations. The source also writes $\log K \ll d$ in the same sentence and assumes $\log K \le p$; the condition recorded here is the latter, which is the one the corollary uses.
- The source's generators are deterministic maps from the latent variable, so $G^{(t)}$ denotes both the map and the distribution it induces; the results write the induced distributions as `\nu_t`.
