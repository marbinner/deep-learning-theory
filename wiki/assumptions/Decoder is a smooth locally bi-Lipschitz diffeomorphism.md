---
type: assumption
summary: "The decoder is an injective smooth map whose distances are distorted by at most a fixed factor in a neighbourhood of each representation."
axis: architecture
source: "[[nelson2026statistical]]"
locator: "Section 3.1 and Appendix A.3.2"
review: draft
---

For each parameter value $\theta$, the decoder $g_\theta$ is injective and smooth with a smooth inverse on its image, and there is a constant $\kappa \ge 0$ such that for every point $z$ of the representation space there is a neighbourhood $U$ of $z$ in which, for all $z,z'\in U$,

$$\frac{1}{1+\kappa}\lVert z-z'\rVert \le \lVert g_\theta(z)-g_\theta(z')\rVert \le (1+\kappa)\lVert z-z'\rVert.$$

The constant $\kappa$ is the local bi-Lipschitz bound of the decoder less one; when $\kappa=0$ the decoder preserves distances locally.

> [!notation]
> - $g_\theta$ — the decoder: the map from representation to model output at parameters $\theta$.
> - $z$ — a representation in the representation space; $z'$ is a second representation.
> - $U$ — a neighbourhood of a representation.
> - $\kappa$ — the excess of the local bi-Lipschitz constant over one.

```quote
We assume that any “decoder” $g_{\theta}$ is injective, smooth (in particular, at least $C^{1}$), and is locally bi-Lipschitz with constant $1+L$. Note that injectivity, smoothness, and local bi-Lipschitzness of $g_{\theta}$ (with any constant) implies that $g_{\theta}$ is diffeomorphic onto its image.
```

## Remarks

- The source states the local bi-Lipschitz property for the decoder at each optimum; it notes that the property is hard to test empirically and argues that some regularizers encourage it.
- An injective smooth map that is locally bi-Lipschitz with a finite constant is a diffeomorphism onto its image by the source's observation.
