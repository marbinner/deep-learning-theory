---
type: result
summary: For every tolerance and confidence level there are exponentially many, in the dimension, independent draws from the sphere that are pairwise nearly orthogonal with that confidence.
rigor: proved
kind: proposition
provenance: published
source: "[[gorban2018blessing]]"
locator: "Proposition 2.1"
assumes: ["[[Inputs uniform on the sphere]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: ["[[Near-orthogonality]]"]
about: "[[High-dimensional geometry]]"
review: draft
---

Let $x_1, \dots, x_N$ be independent draws from the uniform distribution on the sphere $\mathbb{S}^{d-1}(\sqrt d)$ of radius $\sqrt d$ in $\mathbb{R}^d$, let $\varepsilon > 0$ and let $0 < \vartheta < 1$. If

$$N < \exp\left( \frac{\varepsilon^{2} d}{4} \right) \sqrt{\log \frac{1}{1-\vartheta}} ,$$

then the unit vectors $x_1/\sqrt d, \dots, x_N/\sqrt d$ are pairwise [[Near-orthogonality|$\varepsilon$-orthogonal]] with probability greater than $1-\vartheta$.

```quote
Let $\boldsymbol{x}_{1},\ldots,\boldsymbol{x}_{N}$ be be i.i.d. random vectors distributed uniformly (rotationally invariant) on the unit sphere
in Euclidean space $\mathbb{R}^{n}$. For

$$\boxed{N<e^{\frac{\varepsilon^{2}n}{4}}\left[\ln\left(\frac{1}{1-\vartheta}\right)\right]^{\frac{1}{2}}}$$

(1)

all vectors $\boldsymbol{x}_{1},\ldots,\boldsymbol{x}_{N}$ are pairwise $\varepsilon$-orthogonal with probability $P>1-\vartheta$. [46]
```

> [!notation]
> - $\varepsilon$ — a small positive number.
> - $N$ — the number of vectors drawn.
> - $\vartheta$ — the failure probability: the probability that some pair is not $\varepsilon$-orthogonal is at most this number.

## Proof

The source states the proposition and cites the paper it numbers [46] for its proof; it does not prove it in the survey (Section 2).

## Remarks

- The source writes the dimension as `n` and the vectors as `x_1, ..., x_N` on the unit sphere; the statement above uses the wiki's radius-$\sqrt d$ sphere and the same rescaling as in [[Two independent random unit vectors are nearly orthogonal in high dimension]]. The condition on $N$ is unchanged, because it counts vectors and not their norms.
- The bound is exponential: for a fixed $\varepsilon$ and $\vartheta$ the number of vectors that the proposition allows grows like $\exp(\varepsilon^{2} d/4)$.
- The statement restricts no sizes: it holds at every $d$, and it concerns draws and no target, model or algorithm. Those parts of the setup are therefore listed as ones on which it does not depend.
- The source's sentence has the typographical repetition "be be", which the quote keeps as it stands.
