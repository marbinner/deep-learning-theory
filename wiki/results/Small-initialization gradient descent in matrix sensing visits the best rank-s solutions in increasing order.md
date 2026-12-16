---
type: result
summary: Under a small restricted isometry constant and an aligned small initialization, gradient descent on matrix sensing visits the best rank-s solutions in increasing order of rank.
rigor: proved
kind: theorem
provenance: published
source: "[[jin2023understanding]]"
locator: "Theorems 4.1 and 4.2"
assumes: ["[[Matrix factorization regression]]", "[[Positive semidefinite target with distinct singular values]]", "[[Restricted isometry property of order two r star plus one with small constant]]", "[[Aligned small initialization for incremental learning]]", "[[Small step size for gradient descent on matrix sensing]]", "[[Gradient descent (definition)]]", "[[Infinite training time]]", "[[No explicit regularization]]"]
independent-of: []
shows: ["[[Low-rank bias]]"]
quantity: []
uses: ["[[Matrix factorization regression]]"]
models: ["[[Matrix sensing]]"]
about: ["[[Initialization and rank selection]]"]
review: draft
---

Consider [[Matrix sensing (definition)|matrix sensing]] with a [[Positive semidefinite target with distinct singular values|positive semidefinite target]] $Z^\star$ of rank $r_\star$, measurements satisfying [[Restricted isometry property of order two r star plus one with small constant]], and the factorized objective

$$f(U) = \frac{1}{4k} \sum_{i=1}^{k} \bigl( \langle A_i, Z^\star \rangle - \langle A_i, UU^\top \rangle \bigr)^2 = \frac{1}{4} \lVert \mathcal{A}(Z^\star - UU^\top) \rVert^2, \qquad U \in \mathbb{R}^{D \times \hat r},$$

with $\mathcal{A}(Z)_i = \frac{1}{\sqrt{k}} \langle A_i, Z \rangle$. Run [[Gradient descent (definition)|gradient descent]] with step size satisfying [[Small step size for gradient descent on matrix sensing]] from an initialization satisfying [[Aligned small initialization for incremental learning]]. For each rank $s$, let $Z_s^\star$ denote the unique minimizer of the matrix sensing loss over positive semidefinite matrices of rank at most $s$. Then for every $1 \le s \le \min(\hat r, r_\star)$ and all sufficiently small $\alpha$, there is a time $T_\alpha^s$ such that

$$\lVert U_{\alpha,T_\alpha^s} U_{\alpha,T_\alpha^s}^\top - Z_s^\star \rVert_{\mathrm{F}} \le C \alpha^{\frac{1}{M\kappa^2}},$$

and the $(s+1)$-th largest singular value of $U_{\alpha,t}$ tends to zero as $\alpha \to 0$ uniformly for $1 \le t \le T_\alpha^s$. Thus gradient descent visits the best rank-$s$ solutions in the order $s = 1, 2, \dots, \min(\hat r, r_\star)$. Moreover, if $\hat r \le r_\star$, then for all sufficiently small $\alpha$,

$$\lim_{t \to \infty} U_{\alpha,t} U_{\alpha,t}^\top = Z_{\hat r}^\star.$$

In particular, when $\hat r \ge r_\star$, the best rank-$r_\star$ solution is the ground truth $Z^\star$.

> [!notation]
> - $s$ — the rank index.
> - $U_{\alpha,t}$ — the factor after $t$ gradient descent steps from scale $\alpha$.
> - $T_\alpha^s$ — a time at which the iterates approach $Z_s^\star$.
> - $C$ — a constant depending on the target and the initialization direction.
> - $M$ — a universal constant in the exponent.
> - $\mathrm{F}$ — the label of the Frobenius norm.
> - $\kappa$ — the condition measure of the target's singular-value gaps, as in [[Positive semidefinite target with distinct singular values]].
> - $U^\star$ — the target factor, with $Z^\star = U^\star U^{\star\top}$ and orthogonal columns, as in [[Positive semidefinite target with distinct singular values]].

```quote
#### Theorem 4.1 .

Under Assumptions 3.1, 3.2 and 3.3,
consider GD Equation 3
with initialization ${\bm{U}}_{\alpha,0}=\alpha\bar{{\bm{U}}}$
for solving the matrix sensing problem Equation 1.
There exist universal constants $c,M$, constant $C=C({\bm{X}},\bar{{\bm{U}}})$ and a sequence of time points $T_{\alpha}^{1}<T_{\alpha}^{2}<\cdots<T_{\alpha}^{\hat{r}\wedge r_{*}}$ such that
for all $1\leq s\leq\hat{r}\land r_{*}$,
the following holds when $\alpha$ is sufficiently small:

$$\left\|{\bm{U}}_{\alpha,T_{\alpha}^{s}}{\bm{U}}_{\alpha,T_{\alpha}^{s}}^{\top}-{\bm{Z}}_{s}^{*}\right\|_{\mathrm{F}}\leq C\alpha^{\frac{1}{M\kappa^{2}}},$$

(5)

where we recall that ${\bm{Z}}_{s}^{*}$ is the best rank-$s$ solution defined in Definition 1.1.
Moreover, GD follows an incremental learning procedure: we have $\lim_{\alpha\to 0}\max_{1\leq t\leq T_{\alpha}^{s}}\sigma_{s+1}({\bm{U}}_{\alpha,t})=0$ for all $1\leq s\leq\hat{r}\wedge r_{*}$, where $\sigma_{i}({\bm{A}})$ denotes the $i$-th largest singular value of a matrix ${\bm{A}}$.
[...]
#### Theorem 4.2 (Convergence in the under-parameterized regime) .

Suppose that $\hat{r}\leq r^{*}$, then there exists a constant $\bar{\alpha}>0$
such that when $\alpha<\bar{\alpha}$, we have $\lim_{t\to+\infty}{\bm{U}}_{\alpha,t}{\bm{U}}_{\alpha,t}^{\top}={\bm{Z}}_{\hat{r}}^{*}$.
```

## Proof

In [[jin2023understanding]], Appendices C–F prove Theorems 4.1 and 4.2. The proof combines a landscape analysis of the best rank-$s$ solutions under the restricted isometry property with a trajectory analysis that separates the component of the factor along the top $s$ singular subspace of the target from the orthogonal component.

## Remarks

- The source writes the target factor as `X`, the target as `Z^*`, the number of columns of the factor as `\hat{r}`, the rank of the target as `r_*`, the singular values as `\sigma_i`, and the step size as `\mu`; this note uses $U^\star$, $Z^\star$, $\hat r$, $r_\star$, words for singular values, and $\eta$.
- The theorem is for gradient descent with a sufficiently small step size and an initialization whose scale goes to zero; it is not stated for gradient flow from a fixed initialization of given norm.
- The rank that is finally selected is governed by the factorization dimension $\hat r$ and the target rank $r_\star$: when $\hat r \le r_\star$ the limit is the best rank-$\hat r$ solution; when $\hat r \ge r_\star$, the best rank-$r_\star$ solution is the ground truth, and Theorem 4.1 reaches it within the stated error at time $T_\alpha^{r_\star}$. The source states the infinite-time limit only for $\hat r \le r_\star$. The theorem does not compare two initializations of the same norm and different rank in a fixed square factorization.
- Assumption 3.2 of the source, recorded in [[Aligned small initialization for incremental learning]], is shown to hold with high probability for Gaussian initialization ([[jin2023understanding]], Proposition 3.2).
