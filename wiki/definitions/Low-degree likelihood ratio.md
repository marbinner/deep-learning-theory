---
type: definition
kind: object
summary: "The orthogonal projection of the likelihood ratio of a planted and a null distribution onto polynomials of degree at most D in the coordinates of the observation."
source: "[[kunisky2020notes]]"
locator: "Definition 1.14"
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on a measurable subset of $\mathbb{R}^N$, with $\mu$ absolutely continuous with respect to $\nu$, and let $\Lambda=\mathrm{d}\mu/\mathrm{d}\nu$ be the likelihood ratio. For a degree $D$, the **degree-$D$ low-degree likelihood ratio** $\Lambda^{\le D}$ is the orthogonal projection of $\Lambda$ onto the linear space of polynomials of degree at most $D$ in the $N$ coordinates of the observation, with the inner product of $L^2(\nu)$.

```quote
Let $\mathcal{V}^{\leq D}_{n}\subset L^{2}(\mathbb{Q}_{n})$ denote the linear subspace of polynomials $\mathcal{S}_{n}\to\mathbb{R}$ of degree at most $D$.

[...]

Finally, define the $D$-low-degree likelihood ratio ($D$-LDLR) as.
```

> [!notation]
> - $N$ — the number of coordinates of the observation vector.
> - $D$ — the degree of the polynomial projection, the largest total degree in the coordinates of the observation.
> - $\mu$ — a probability distribution on the observation: the planted distribution.
> - $\nu$ — a probability distribution on the observation: the null distribution.
> - $\Lambda$ — the likelihood ratio of $\mu$ to $\nu$, $\Lambda=\mathrm{d}\mu/\mathrm{d}\nu$; its projection $\Lambda^{\le D}$ is the degree-$D$ low-degree likelihood ratio.

## Remarks

- The source writes the two distributions as `\mathbb{P}_n` and `\mathbb{Q}_n`, the likelihood ratio as `L_n` and its projection as `L_n^{\leq D}`; this note writes $\mu$, $\nu$, $\Lambda$ and $\Lambda^{\le D}$, because $L$ is the depth and $\mathbb{P}$ is the probability of an event in this wiki.
- The projection is taken in $L^2(\nu)$, the inner product weighted by the null distribution (Definition 1.8 of [[kunisky2020notes]]). The observation is a real-valued vector in $\mathbb{R}^N$; a matrix or tensor is treated as a vector of its entries.
- The degree $D$ is the total degree in the coordinates of the observation. The source also discusses a variant of coordinate degree, where each monomial may use at most $D$ coordinates with arbitrary powers (Section 4.2.4).
