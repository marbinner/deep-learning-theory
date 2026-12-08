---
type: conjecture
summary: For matrix factorization regression, gradient flow from a full-rank initialization converges to a minimum nuclear norm solution as the initialization goes to zero.
status: open
provenance: published
source: "[[gunasekar2017implicit]]"
locator: "Conjecture in Section 3"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

For any full-rank initial matrix $Z_0$ in [[matrix factorization regression]], if

$$\hat Z = \lim_{\alpha\to 0} Z_\infty(\alpha Z_0)$$

exists and is a global optimum with $\mathcal{A}(\hat Z) = v$, then $\hat Z$ is a minimum nuclear norm solution:

$$\hat Z \in \arg\min_{Z \succeq 0} \left\{ \lVert Z \rVert_\star : \mathcal{A}(Z) = v \right\} .$$

> [!notation]
> - $Z_0$ — the initial matrix, taken to be full rank.
> - $Z_\infty$ — the limit of $Z_t$ as $t \to \infty$.
> - $\alpha$ — the scale of the initial matrix.

## Remarks

- The source proves the conjecture when the measurement matrices commute, which is the result [[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]], and reports empirical evidence for the general case.
- The limit is taken as the initialization goes to zero. The source notes that a finite step size or a finite initialization can select another solution.
