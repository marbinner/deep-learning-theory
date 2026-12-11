---
type: definition
kind: property
summary: Two unit vectors are epsilon-orthogonal when the absolute value of their inner product is below epsilon; a set of vectors is pairwise epsilon-orthogonal when every two distinct members are.
source: "[[gorban2018blessing]]"
locator: "Section 2"
review: draft
---

Two unit vectors $x, x' \in \mathbb{R}^d$ are **$\varepsilon$-orthogonal** when

$$\lvert \langle x, x' \rangle \rvert < \varepsilon ,$$

for a given $\varepsilon > 0$. A set of vectors is **pairwise $\varepsilon$-orthogonal** when every two distinct members of it are. The property is about the directions of the vectors: for two vectors of norm $\sqrt d$ it is the condition $\lvert \langle x, x' \rangle \rvert < \varepsilon d$, which is the same condition on their normalizations $x/\sqrt d$ and $x'/\sqrt d$.

```quote
We call vectors $\boldsymbol{x}$, $\boldsymbol{y}$ from Euclidean space $\mathbb{R}^{n}$ $\varepsilon$-orthogonal if $|(\boldsymbol{x},\boldsymbol{y})|<\varepsilon$ ($\varepsilon>0$).
```

> [!notation]
> - $\varepsilon$ — a small positive number.

## Remarks

- The quantity $\lvert \langle x, x' \rangle \rvert$ is the absolute value of the cosine of the angle between the two unit vectors, so $\varepsilon$-orthogonality says that the angle is within $\arcsin \varepsilon$ of a right angle. In two or three dimensions a small $\varepsilon$ is a strong condition; in high dimension it is what independent random directions do.
- The source defines the term for vectors in Euclidean space and then applies it to unit vectors; this note states it for unit vectors, which is the case the results below use. The source writes the vectors as `x`, `y` in $\mathbb{R}^n$ and the inner product as `(x,y)`.
- The property is not a condition on a setup: it is what the results below say holds, and it names no part of the setup.
