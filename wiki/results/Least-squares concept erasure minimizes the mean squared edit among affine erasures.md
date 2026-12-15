---
type: result
summary: Among affine erasures that make the edited representation linearly guarded, least-squares concept erasure minimizes the mean squared edit distance for every positive semi-definite inner product.
rigor: proved
kind: theorem
provenance: published
source: "[[belrose2023leace]]"
locator: "Theorems 4.2 and 4.3, Eq. (1)"
assumes: ["[[Representation and concept labels with finite second moments]]", "[[One-hot concept labels with positive class probability]]", "[[Least-squares concept erasure]]"]
independent-of: [architecture, initialization, objective, regime]
quantity: ["[[Mean squared edit distance]]"]
shows: ["[[Linear guardedness]]"]
review: draft
---

Let $x \in \mathbb{R}^d$ and $z \in \mathbb{R}^k$ have finite second moments, with $z$ one-hot concept labels of positive class probability, let $\mu = \mathbb{E}[x]$, $\Sigma = \operatorname{Cov}(x, x)$ and $\Sigma_{xz} = \operatorname{Cov}(x, z)$, and let $M$ be any positive semi-definite matrix defining a (possibly degenerate) inner product. The transformation $r_{\mathrm{LEACE}}$ of [[Least-squares concept erasure]] is the pair $(P^\star, c^\star)$ with

$$P^\star = I - A^{+} \Pi_{A\Sigma_{xz}} A, \qquad c^\star = \mu - P^\star \mu,$$

where $A = (\Sigma^{1/2})^{+}$; it minimizes the [[Mean squared edit distance]] $\mathbb{E}\lVert P x + c - x \rVert_M^2$ over all affine maps $P x + c$ whose output has zero cross-covariance with $z$, and hence whose output [[Linear guardedness|linearly guards]] $z$. The minimizer is unique up to columns corresponding to zero-variance directions of $x$ and rows corresponding to zero-weighted directions of $M$.

```quote
Let ${\mathrm{X}}$ and ${\mathrm{Z}}$ be centered random vectors taking values in $\mathbb{R}^{d}$ and $\mathbb{R}^{k}$ respectively, each of finite second moment. [...] has the following solution: [...] $\displaystyle\mathbf{P^{*}}=\mathbf{I}-\mathbf{W}^{+}\mathbf{P}_{\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}}}\mathbf{W},$ where $\mathbf{W}$ is the whitening transformation $(\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{X}}}^{1/2})^{+}$ and $\mathbf{P}_{\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}}}=(\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}})(\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}})^{+}$ is the orthogonal projection matrix onto $\mathrm{colsp}(\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}})$. [...] Let ${\mathrm{X}}$ and ${\mathrm{Z}}$ be random vectors taking values in $\mathbb{R}^{d}$ and $\mathbb{R}^{k}$ respectively, each of finite second moment. Define $\mathbf{M}$ and $\mathbf{P^{*}}$ as in Theorem 4.2 and $\mathbf{b^{*}}=\mathbb{E}[{\mathrm{X}}]-\mathbf{P^{*}}\mathbb{E}[{\mathrm{X}}]$. Then $(\mathbf{P^{*}},\mathbf{b^{*}})$ minimizes $\mathbb{E}\big\|\mathbf{P}{\mathrm{X}}+\mathbf{b}-{\mathrm{X}}\big\|^{2}$, subject to $\mathrm{Cov}(\mathbf{P}{\mathrm{X}}+\mathbf{b},{\mathrm{Z}})=\mathbf{0}$.
```

> [!notation]
> - $P^\star$ — the linear part of the optimal affine erasure, a matrix in $\mathbb{R}^{d \times d}$.
> - $c^\star$ — the bias of the optimal affine erasure, a vector in $\mathbb{R}^d$.
> - $P$ — the linear part of a candidate affine erasure, a matrix in $\mathbb{R}^{d \times d}$.
> - $c$ — the bias of a candidate affine erasure, a vector in $\mathbb{R}^d$.

## Proof

The source proves the centered case in Theorem 4.2 through two independent proofs in Appendix E: an algebraic proof that diagonalizes the inner product and decomposes the problem into independent row optimizations, and a covector proof in the Hilbert space of scalar random variables. Theorem 4.3 extends the result to uncentered representations and derives the mean-preserving bias by completing the square in the objective. Appendix F gives a two-dimensional example in which the optimal map is oblique rather than orthogonal.

## Remarks

- The source notes that the whitening and unwhitening make $r_{\mathrm{LEACE}}$ generally an oblique projection, not an orthogonal one (Section 4.2).
- The source states that the optimal matrix is unique except for columns corresponding to components of zero variance and rows corresponding to zero-weighted components of the inner product (Appendix E.1).
- The same formula applies to continuous concept vectors with least-squares regression loss, since the proofs make no categorical assumption on the labels (Section 4.3).
