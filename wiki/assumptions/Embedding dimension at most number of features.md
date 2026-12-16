---
type: assumption
summary: "The output dimension is at most the number of features, the input dimension grows faster than the square of n times the number of augmentations, and the noise-to-sample-size ratio vanishes."
axis: regime
source: "[[xue2023which]]"
locator: "Theorem 5.1 and Assumptions 3.2–3.3"
review: draft
---

The embedding dimension $r$ satisfies $r\le\kappa$, the input dimension $d$ grows faster than $n^2a^2$, and the ratio of the noise variance to $an$ vanishes, where $n$ is the number of original examples and $a$ the number of augmentations per example. Theorem 5.1 sets the subclass mean to zero.

```quote
For clarity, we let $\mu_{2}=0$.
[...]
Assume $p\leq K$. Let $L$ be the $(K+1)$-element tuple $\big[1,\phi_{1}^{2},\phi_{2}^{2},\frac{\phi_{3}^{2}}{K-2},\dots,\frac{\phi_{K}^{2}}{K-2}\big]$ whose last $K$ elements are the variances of features.
[...]
#### Assumption 3.2 (High dimensional regime) .
$d$ is at least $\omega(n^{2}m^{2})$.
[...]
The noise-to-sample-size ratio is not too large $\frac{\sigma_{\xi}^{2}}{mn}=o(1)$.
```

> [!notation]
> - $r$ — the output dimension of the linear model.
> - $\kappa$ — the number of latent features.
> - $a$ — the number of augmentations per example.

## Remarks

The condition says the embedding space is not large enough to represent all $\kappa$ features, which the source notes would require $\kappa+1$ dimensions. It combines Theorem 5.1's assumption with the high-dimensional and sample-size assumptions stated earlier in Section 3.
