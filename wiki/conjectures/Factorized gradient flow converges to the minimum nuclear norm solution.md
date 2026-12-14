---
type: conjecture
summary: For matrix factorization regression, gradient flow from a full-rank initialization converges to a minimum nuclear norm solution as the initialization goes to zero.
status: refuted
provenance: published
source: "[[gunasekar2017implicit]]"
locator: "Conjecture in Section 3"
assumes: ["[[Matrix factorization regression]]", "[[No explicit regularization]]", "[[Full-rank initialization at vanishing scale]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]", "[[Convergence to a global minimum that fits the data]]"]
independent-of: [data, target]
shows: ["[[Implicit bias]]"]
contradicts: ["[[Gradient flow on a matrix factorization follows greedy low-rank learning and can miss the minimum nuclear norm solution]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Run [[Gradient flow (definition)|gradient flow]] on [[matrix factorization regression]] from a [[full-rank initialization at vanishing scale]], $\alpha Z_0$ with any full-rank matrix $Z_0$. If

$$\hat Z = \lim_{\alpha\to 0} Z_\infty(\alpha Z_0)$$

exists and is a global optimum with $\mathcal{A}(\hat Z) = v$, then $\hat Z$ is a minimum nuclear norm solution:

$$\hat Z \in \arg\min_{Z \succeq 0} \left\{ \lVert Z \rVert_\star : \mathcal{A}(Z) = v \right\} .$$

```quote
Based on the preliminary experiments in Section 2 and a more comprehensive numerical study discussed in Section 5, we state our main conjecture as follows: [...] For any full rank $X_{\textrm{init}}$, if $\widehat{X}=\lim_{\alpha\to 0}X_{\infty}(\alpha X_{\textrm{init}})$ exists and is a global optima for (1) with $\mathcal{A}(\widehat{X})=y$, then $\widehat{X}\in\argmin_{X\succeq 0}\ \norm{X}_{*}\ \textrm{s.t.}\ \mathcal{A}(X)=y$.
```

> [!notation]
> - $Z_0$ — the initial matrix, taken to be full rank.
> - $Z_\infty$ — the limit of $Z_t$ as $t \to \infty$.
> - $\alpha$ — the scale of the initial matrix.

## Remarks

- The source proves the conjecture when the measurement matrices commute, which is the result [[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]], and reports empirical evidence for the general case.
- The conjecture is for any measurement matrices and any measurements. That the limit exists and fits the measurements is part of its hypothesis: [[convergence to a global minimum that fits the data]].
- The limit is taken as the initialization goes to zero. The source notes that a finite step size or a finite initialization can select another solution.
