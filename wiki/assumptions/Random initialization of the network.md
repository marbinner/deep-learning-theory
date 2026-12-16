---
type: assumption
summary: The network parameters are drawn from a random initialization, and the guarantee holds with probability at least one minus delta over that draw.
axis: initialization
source: "[[lucas2021analyzing]]"
locator: "Theorem 8 and Appendix D.1"
review: draft
---

The network starts from a random initialization $\theta_0$; the statement holds with probability at least $1 - \delta$ over the draw, for a given $\delta > 0$.

```quote
For all $\delta>0$ and $\eta_{0}<\eta_{\textrm{critical}}$, there exists $M\in\mathbb{N}$ such that for every $m>M$, with probability at least $1-\delta$ over random initialization, gradient descent with learning rate $\eta=\eta_{0}/m$ satisfies,
```

> [!notation]
> - $\delta$ — the failure probability of the high-probability guarantee.

## Remarks

- The source states the guarantee over random initialization without spelling out a particular distribution in Appendix D.1; it borrows the setting of Lee et al. (2019).
- For empirical results on the interpolation phenomenon, the same note records that the starting parameters are random, even when the distribution differs between papers.
