---
type: assumption
summary: "A language model starts to use tokens at a distance k once the data show their correlation above the noise of counting, and the loss that is left within this distance falls faster with the data than the rest."
axis: trajectory
source: "[[cagnetta2026deriving]]"
locator: "Section 3, Eqs. (4), (5) and (28); Appendix A, Eqs. (25) to (40)"
review: draft
---

A model is trained on $n$ tokens. Two properties of the trained model are assumed.

- **Horizon.** The model gains nothing from the token $k$ positions back, for a distance $k$, until the largest singular value of the covariance between tokens at this distance exceeds the noise of its estimate from $n$ tokens, which is of order $n^{-1/2}$. The largest distance that passes is the horizon $k^\star(n)$.
- **Fast learning.** For distances below the horizon, the part of the loss that comes from an imperfect use of the token falls as $n^{-\delta}$, with $\delta$ larger than the exponent with which the horizon itself lowers the loss.

```quote
The assumption that the $\mathcal{E}_{n}(P)$ are not dominant implies that most of the language structure on context scales $n\ll n^{*}(P)$ is already acquired by a model trained with $P$ data. Whether this assumption of fast learning within the time horizon holds is clearly architecture-dependent
```

> [!notation]
> - $k^\star(n)$ — the largest distance at which $n$ tokens show a correlation above the noise.
> - $\delta$ — the exponent with which the excess loss within the horizon falls with the number of tokens.

## Remarks

- The source expects the second part to fail for shallow networks, kernel methods and $n$-gram models, whose use of a longer context suffers from its dimension (Section 3).
- For a small transformer on TinyStories and contexts up to 12 tokens, the fitted exponents of the excess loss are above the exponent of the horizon (Fig. 6), in agreement with the second part.
