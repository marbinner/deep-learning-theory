---
type: result
summary: When the adversary's unit set matches the covariance norm, one Gaussian classifier is optimal at every budget; when it does not, the optimal classifier changes with the budget and features below the budget can be erased.
rigor: proved
kind: proposition
provenance: published
source: "[[bhagoji2019lower]]"
locator: "Section 4.1"
assumes: ["[[Gaussian class conditionals with a shared covariance]]"]
uses: ["[[In the shared-covariance Gaussian model the optimal robust error is set by a convex program]]"]
independent-of: [algorithm, architecture, initialization, objective, regime]
models: ["[[Gaussian mixture classification]]"]
review: draft
---

Consider the [[Gaussian class conditionals with a shared covariance|shared-covariance Gaussian task]] with covariance $\Gamma$ and mean $\mu$, with perturbations in $r\mathcal{K}$ as in [[In the shared-covariance Gaussian model the optimal robust error is set by a convex program]]. If $\mathcal{K}$ is the unit ball of the covariance norm $\lVert\cdot\rVert_\Gamma$, then $\alpha^\star(r,\mu)=\lVert\mu\rVert_\Gamma-r$ and the same linear classifier is optimal for every budget $r$. In general $\alpha^\star(0,\mu)=\lVert\mu\rVert_\Gamma$ and $\alpha^\star(\lVert\mu\rVert_{\mathcal{K}},\mu)=0$, and $\alpha^\star(r,\mu)$ can be nontrivially convex for budgets between them. When the two norms differ, the optimal modification of the classifier is not proportional to $\mu$, the optimal classifier varies with the adversarial budget, and for an $\ell_\infty$ adversary with isotropic covariance the coordinates of the class mean whose magnitude is below the budget can be erased completely, so features useful without an adversary may be useless with one.

> [!notation]
> - $\mu$ — the class mean vector, with the class means at $\mu$ and $-\mu$.
> - $\Gamma$ — the positive-definite covariance shared by the two class-conditional Gaussians.
> - $r$ — the adversarial budget; the source writes it `beta`.
> - $\mathcal{K}$ — the closed, convex, absorbing and origin-symmetric perturbation unit set; the source writes it `\mathcal{B}`.
> - $\alpha^\star(r,\mu)$ — the optimal value of the convex program in the class mean, the covariance norm and the adversarial budget.

```quote
Matching norms for data and adversary: When $\mathcal{B}$ is the unit ball derived from $\Sigma$, the optimization problem (4) has a very simple solution: $\alpha^{*}(\beta,\mu)=\|\mu\|_{\Sigma}-\beta$, $y=\alpha\mu$, $z=\beta\mu$, and $w=\frac{1}{\|\mu\|_{\Sigma}}\Sigma^{-1}\mu$.
Thus, the same classifier is optimal for all adversarial budgets.
In general, $\alpha^{*}(0,\mu)=\|\mu\|_{\Sigma}$ and $\alpha^{*}(\|\mu\|_{\mathcal{B}},\mu)=0$, but $\alpha^{*}(\beta,\mu)$ can be nontrivially convex for $0\leq\beta\leq\|\mu\|_{\mathcal{B}}$.
When there is a difference between the two seminorms, the optimal modification is not proportional to $\mu$, which can be used by the adversary.
The optimal classifier varies with the adversarial budget, so there is a trade-off between accuracy and robust accuracy.

[...]

$\ell_{\infty}$ adversaries: In Figure 2, we illustrate this phenomenon for an $\ell_{\infty}$ adversary.
We plot $\alpha(\beta,\mu)$ for $\Sigma=I$ (so $\|\cdot\|_{\Sigma}=\|\cdot\|_{2}$) and taking $\mathcal{B}$ to be the $\ell_{\infty}$ unit ball (so $\|\cdot\|_{\mathcal{B}}=\|\cdot\|_{\infty}$).
In this case (4) has an explicit solution. [...] Due to the mismatch between the seminorms governing the data and adversary, the value of $\beta$ determines which features are useful for classification, since features less than $\beta$ can be completely erased. [...] lead to the presence of non-robust features that are nevertheless useful for classification.
```

## Proof

In the source, Section 4.1. When the adversarial unit ball is the covariance ball, the solution of the convex program is $\alpha^\star(r,\mu)=\lVert\mu\rVert_\Gamma-r$ and the optimal weight vector is proportional to $\Gamma^{-1}\mu$ independently of the budget. When the norms differ, the minimizing split of $\mu$ changes with $r$; the source computes it explicitly for the $\ell_\infty$ adversary with $\Gamma=I_d$ by clipping each coordinate of $\mu$ at the budget. The statement is a consequence of the convex program of Theorem 2 and the optimality of linear classifiers there.

## Remarks

- The source writes the budget as `beta`, the covariance norm as `\| . \|_\Sigma` and the perturbation unit set as `\mathcal{B}`; this note writes $r$, $\lVert\cdot\rVert_\Gamma$ and $\mathcal{K}$.
- The trade-off here is between the classifiers that are best at different budgets: without an adversary the optimal classifier is the mean classifier in the covariance geometry, while for $r>0$ the optimal classifier redirects weight away from features the adversary can erase. It does not say that no single classifier can be accurate and robust; it says the optimal linear classifier depends on the budget whenever the two geometries disagree.
- The source connects the mismatch to non-robust features: a coordinate with small mean is useful without an adversary and can be removed completely by an adversary whose budget exceeds its mean. The source says a similar observation was made in concurrent work by Ilyas et al. (Section 4.1).
