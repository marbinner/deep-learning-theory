---
type: assumption
summary: Gradient descent uses learning rate eta = eta_0/m with eta_0 below the critical value determined by the tangent kernel.
axis: algorithm
source: "[[lucas2021analyzing]]"
locator: "Theorem 8, Appendix D.1"
review: draft
---

Training is by gradient descent with learning rate

$$\eta = \frac{\eta_0}{m},$$

where $\eta_0 < \eta_{\mathrm{critical}}$, with $\eta_{\mathrm{critical}}$ the threshold of [[Full-rank tangent kernel with finite singular values]].

```quote
For all $\delta>0$ and $\eta_{0}<\eta_{\textrm{critical}}$, there exists $M\in\mathbb{N}$ such that for every $m>M$, with probability at least $1-\delta$ over random initialization, gradient descent with learning rate $\eta=\eta_{0}/m$ satisfies,
```

> [!notation]
> - $\eta_0$ — the width-independent scale of the learning rate.
> - $\eta_{\mathrm{critical}}$ — the critical learning rate $2 / (\lambda_{\min} + \lambda_{\max})$ defined from the tangent kernel.
> - $\delta$ — the failure probability of the high-probability guarantee.
> - $T$ — the fixed number of gradient-descent steps.

## Remarks

- This is the algorithmic condition of [[lucas2021analyzing]], Theorem 8. The learning rate is $\eta=\eta_0/m$, and Lemma 6 bounds the distance moved after $T$ steps by $O(m^{-1/2})$.
- The source derives the condition from the lazy-training result of Lee et al. (2019).
