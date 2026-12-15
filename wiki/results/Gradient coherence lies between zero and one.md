---
type: result
summary: "The gradient coherence of any non-degenerate probability distribution on vectors lies between zero and one, equals zero exactly when the mean vector is zero, and equals one exactly when all vectors are equal."
rigor: proved
kind: theorem
provenance: published
source: "[[chatterjee2020making]]"
locator: "Theorem 1 (Boundedness)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Gradient coherence]]"]
quantity: ["[[Gradient coherence]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

Let $\mathcal{G}$ be a probability distribution on vectors in $\mathbb{R}^p$ with $\mathbb{E}[v^\top v] > 0$, and let $\alpha(\mathcal{G})$ be its [[Gradient coherence]]. Then

$$0 \le \alpha(\mathcal{G}) \le 1.$$

Moreover, $\alpha(\mathcal{G}) = 0$ if and only if $\mathbb{E}[v] = 0$, and $\alpha(\mathcal{G}) = 1$ if and only if all vectors in the support of $\mathcal{G}$ are equal.

```quote
#### Theorem 1 (Boundedness) .

We have $0\leq\alpha(\mathcal{V})\leq 1$. In particular, $\alpha(\mathcal{V})=0$ iff $\E_{v\sim\mathcal{V}}[v]=0$ and $\alpha(\mathcal{V})=1$ iff all the vectors are equal.
```

## Proof

In the source, by expanding $\mathbb{E}[v^\top v'] = \mathbb{E}[v]^\top \mathbb{E}[v] \ge 0$ for the lower bound, and by the non-negativity of $\mathbb{E}[\lVert \mathbb{E}[v] - v' \rVert^2] = \mathbb{E}[\lVert v \rVert^2] - \lVert \mathbb{E}[v] \rVert^2$ for the upper bound; equality in the upper bound holds only when every vector equals the mean.

## Remarks

- The theorem is a statement about a probability distribution on vectors in a Euclidean space and holds for every choice of the parts of a learning setup; it needs no model or architecture.
- The denominator is assumed positive, as the source assumes that there is at least one nonzero vector in the support of $\mathcal{G}$ (Section 4); if all vectors are zero, $\alpha$ is not defined.
