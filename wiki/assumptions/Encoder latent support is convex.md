---
type: assumption
summary: "For each parameter value, the distribution of representations obtained by pushing the data distribution through the encoder has convex support."
axis: [data, architecture]
source: "[[nelson2026statistical]]"
locator: "Section 3.1, Theorem 1 and Appendix A.3.2"
review: draft
---

For each parameter value $\theta$, the support of the distribution obtained by pushing the data distribution through the encoder $e_\theta$ is a convex subset of representation space. The condition is joint on the data distribution and the encoder because it requires that every convex combination of attainable representations is also in the support of the representations of the data distribution.

> [!notation]
> - $e_\theta$ — the encoder: the map from input to representation at parameters $\theta$.

```quote
Let $\mathbf{P}(x)$ be a data distribution, and let $\mathcal{M}$ be a model with a parameter space $\Theta$. Let $F:\theta\mapsto f_{\theta}$, $G:\theta\mapsto g_{\theta}$ and $H:\theta\mapsto g_{\theta}\circ f_{\theta}$, where $g_{\theta}$ is a smooth diffeomorphism and the pushforward of $\mathbf{P}$ through $f_{\theta}$ has convex support.
```

## Remarks

- The convexity of the representation support is used in the source's proof to combine the local bi-Lipschitz bounds into a global bound and to apply the Mazur–Ulam theorem.
- It is a condition on the pair of data distribution and encoder, and it can fail for a nonlinear encoder of a non-convex input distribution.
