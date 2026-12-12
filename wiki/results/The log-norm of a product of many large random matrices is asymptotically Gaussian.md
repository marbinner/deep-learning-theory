---
type: result
summary: In a product of many large random matrices whose number of factors and widths grow together, the log-norm of the product applied to a fixed unit vector is asymptotically Gaussian with an explicit variance.
rigor: proved
kind: theorem
provenance: published
source: "[[hanin2019products]]"
locator: "Theorem 1, with the joint limit of Eq. (8)"
assumes: ["[[Joint scaling limit of the number of factors and the widths]]"]
independent-of: [data, target, objective, algorithm]
quantity: []
uses: []
models: []
architectures: []
about: ["[[Free probability and random matrices]]"]
review: draft
---

> [!notation]
> - $M^{(d)}$ — the product of $d$ independent rectangular random matrices of the source's model, of sizes $n_d \times n_{d-1}$ down to $n_1 \times n_0$, acting on a fixed unit vector $u$.
> - $D^{(i)}$ — the diagonal matrix of the $i$-th factor of the product, with i.i.d. Bernoulli($p$) entries.
> - $\mu$ — the distribution of the i.i.d. centred unit-variance entries of the factors, with all moments finite; $\mu_4$ its fourth moment.
> - $u$ — the fixed unit vector on which the product acts.
> - $\beta$ — the asymptotic variance of the log-norm in the joint limit.
> - $d_{\mathrm{KS}}$ — the Kolmogorov–Smirnov distance between two distributions.

Fix $p \in (0, 1]$ and let $\mu$ be a distribution on $\mathbb{R}$ whose entries are centred, of unit variance, symmetric, with all moments finite and no atoms (the source's conditions (i)–(iv)). Let $M^{(d)} = X^{(d)} \cdots X^{(1)}$ be the product of $d$ independent rectangular random matrices of sizes $n_d \times n_{d-1}$ down to $n_1 \times n_0$, where $X^{(i)} = (p\, n_{i-1})^{-1/2} D^{(i)} W^{(i)}$ with $D^{(i)}$ diagonal with i.i.d. Bernoulli($p$) entries and $W^{(i)}$ with i.i.d. entries drawn from $\mu$. Let $u$ be a fixed unit vector. In the joint limit in which the number of factors and every width tend to infinity together, with $0 < \limsup_{d\to\infty}\sum_{i=1}^{d} 1/n_i < \infty$ (the paper's regime (8), and $n_0$ fixed — the paper "specifically do[es] not take $n_{0}$ to infinity"; [[Joint scaling limit of the number of factors and the widths]]), the squared norm of the product applied to $u$ is approximately log-normal with variance parameter

$$\beta = \left(\frac{3}{p} - 1\right) \sum_{i=1}^{d} \frac{1}{n_i} + \frac{\mu_4 - 3}{p\, n_1} \lVert u \rVert_4^4 ,$$

both in distribution and in moments: the Kolmogorov–Smirnov distance between the log-norm $\log\bigl(\frac{n_0}{n_d} \lVert M^{(d)} u \rVert_2^2\bigr)$ and the Gaussian $\mathcal{N}(-\frac{1}{2}\beta, \beta)$ is at most $O\bigl(\sum_{i=1}^{d} n_i^{-2}\bigr)^{1/5}$, with the implicit constant uniform for $p$ in a compact subset of $(0,1]$ and for $\beta$ in a compact set bounded away from $\beta=0$, and every moment of the squared norm converges to the moment of the log-normal law.

```quote
Theorem 1. Fix $p\in(0,1]$, and a distribution $\mu$ satisfying (i)-(iv) above. Let $\vec{u}\in\mathbb{R}^{n_{0}}$ be some fixed unit vector, $\left\|\vec{u}\right\|_{2}=1,$ and for any choice of $d$, $n_{0},\ldots,n_{d}$, set [...] Let ${M}^{(d)}={X}^{(d)}\cdots{X}^{(1)}$ be as in (2). Then, the norm of the vector ${M}^{(d)}\vec{u}$ is approximately log-normal distributed: [...] This approximation holds both in the sense of distribution and of moments. More precisely, with $d_{\mathrm{KS}}$ denoting Kolomogov-Smirnov distance, [...] where the implicit constant is uniform for $p$ in a compact subset of $(0,1]$, and $\beta$ in a compact set bounded away from $\beta=0$.
```

## Proof

The source proves it in Sections 3 and 4 of [[hanin2019products]]: the moment bound of the theorem is proved by a path-counting argument over the terms of the product (Section 3), and the Kolmogorov–Smirnov bound by a central limit theorem for martingales applied to the increments of the log-norm across the factors (Section 4).

## Remarks

- The result holds in the joint scaling limit only: the two limits $d \to \infty$ and $n_i \to \infty$ do not commute, and the limits taken one after the other give a degenerate answer, with the log-norm converging to zero or diverging (Section 1.1 of the source). The theorem is therefore a statement about products whose number of factors and widths grow together.
- The variance $\beta$ depends on the fourth moment $\mu_4$ of the entries only through the term $\frac{\mu_4 - 3}{p\, n_1} \lVert u \rVert_4^4$, which is a $1/n_1$ correction when all widths are equal and of order $d$; the distribution is otherwise universal over the class of entry distributions satisfying the four conditions.
- The theorem is stated for the norm of the product applied to one fixed vector $u$; Proposition 2 identifies the joint law of the squared norms for a collection of vectors with that of the layer-to-layer Jacobians (for $p = \frac{1}{2}$), while the joint law of the $\lVert M^{(d)}\vec{u}^{(\ell)} \rVert^2$ for several vectors and the limiting spectral distribution of $M^{(d)}$ are, the source says, questions it leaves open for forthcoming work (Section 1.3).