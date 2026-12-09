---
type: result
summary: Gradient flow with infinitesimal initialization on a symmetric positive semidefinite matrix factorization follows, phase by phase, a greedy rank-increasing algorithm, and can converge to a solution that is not of minimum nuclear norm.
rigor: proved
kind: theorem
provenance: published
source: "[[li2021towards]]"
locator: "Theorems 5.6 and 5.8, Example 5.9"
assumes: ["[[Positive semidefinite symmetric matrix factorization with a convex loss]]", "[[Unique top eigenvalue of the negative gradient at the origin]]", "[[Full-rank initialization at vanishing scale]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target]
shows: ["[[Low-rank bias]]"]
contradicts: ["[[Factorized gradient flow converges to the minimum nuclear norm solution]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Consider [[matrix factorization regression]] with a symmetric positive semidefinite target, parameterized as $W = UU^\top$ and fitted by minimizing a convex loss $f(W)$ by [[gradient flow (definition)|gradient flow]]. Suppose the negative gradient at the origin has a unique top eigenvalue, $\mu_1 > \max\{\mu_2, 0\}$ with $\mu_1 = \lambda_1(-\nabla f(0))$ and $\mu_2 = \lambda_2(-\nabla f(0))$, and $f$ is locally analytic. Then gradient flow from an initialization converging to zero with positive alignment with the top eigenvector $u_1 u_1^\top$ starts along that direction, and if the rank-$1$ critical point it approaches is a minimizer of $f$ over all positive semidefinite matrices, gradient flow converges to it. The trajectory in each phase matches that of Greedy Low-Rank Learning (GLRL), the algorithm that optimizes under a rank constraint and raises the constraint by one whenever it fails to reach a global minimizer.

> [!notation]
> - $\mu_1$ — the largest eigenvalue of the negative gradient of the loss at the origin.
> - $\mu_2$ — the second largest eigenvalue of the negative gradient of the loss at the origin.
> - $\lambda_1$ — the largest eigenvalue of a symmetric matrix; here of $-\nabla f(0)$.

```quote
Under Assumption 5.5, the following limit ${\bm{W}}^{\mathrm{G}}_{1}(t)$ exists and is a solution of (2). [...] Let $\{{\bm{W}}_{\alpha}\}\subseteq{\mathbb{S}}^{+}_{d}$ be PSD matrices converging to ${\bm{0}}$ with positive alignment with ${\bm{u}}_{1}{\bm{u}}_{1}^{\top}$ as $\alpha\to 0$ [...] Then $\forall t\in\mathbb{R}$, there is a constant $C>0$ such that [...] Under Assumptions 5.5 and 5.7, if $\|{\bm{W}}^{\mathrm{G}}_{1}(t)\|_{\mathrm{F}}$ is bounded for all $t\geq 0$, then the limit $\overline{{}{\bm{W}}}_{1}:=\lim_{t\to+\infty}{\bm{W}}^{\mathrm{G}}_{1}(t)$ exists. Further, if $\overline{{}{\bm{W}}}_{1}$ is a minimizer of $f(\,\cdot\,)$ in ${\mathbb{S}}^{+}_{d}$, then for PSD matrices $\{{\bm{W}}_{\alpha}\}\subseteq{\mathbb{S}}^{+}_{d}$ converging to ${\bm{0}}$ with positive alignment with ${\bm{u}}_{1}{\bm{u}}_{1}^{\top}$ as $\alpha\to 0$, it holds that $\lim_{\alpha\to 0}\lim_{t\to+\infty}\phi({\bm{W}}_{\alpha},t)=\overline{{}{\bm{W}}}_{1}$.
```

## Proof

In the source, Theorems 5.6 and 5.8 with their proofs in Appendices F and G: the first phase is analyzed by linearization around the origin, which shows the trajectory follows the top eigenvector direction, and the second by a local analysis around the rank-1 critical point under analyticity.

## Remarks

- The equivalence of gradient flow and GLRL is proved under regularity conditions (unique top eigenvalues, local analyticity, boundedness in the first phase) that the source expects to hold generically but leaves to future work to justify.
- Example 5.9 of [[li2021towards]] constructs a $4$-by-$4$ matrix completion problem in which every rank-1 stationary point attains the global minimum and none minimizes the nuclear norm, so gradient flow with infinitesimal initialization converges to a solution that is not of minimum nuclear norm: a counterexample to [[Factorized gradient flow converges to the minimum nuclear norm solution]], the conjecture of [[gunasekar2017implicit]].
- The source writes the factor as `U`, the product as `W`, the loss as `f` and the trajectory as `\phi`; this wiki writes the product $W = UU^\top$ as in [[Matrix factorization regression]].
- This result replaces the norm picture of the implicit bias with a rank picture: gradient flow raises the rank one step at a time and stops at the first rank that fits, which is why the solution need not minimize any norm.
