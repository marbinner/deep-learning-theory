---
type: result
summary: On a 2-by-2 matrix completion problem, gradient flow on a deep factorization drives every norm and quasi-norm to infinity while the effective rank and the distance from the infimal rank go to their minima.
rigor: proved
kind: theorem
provenance: published
source: "[[razin2020implicit]]"
locator: "Theorem 1 and Corollary 1"
assumes: ["[[Deep matrix factorization]]", "[[Two-entry matrix completion problem]]", "[[Balanced initialization of a deep matrix factorization]]", "[[Product matrix has positive determinant at initialization]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
independent-of: [data, objective]
shows: ["[[Low-rank bias]]"]
quantity: ["[[Effective rank of a matrix (definition)]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Consider the [[Two-entry matrix completion problem]] of [[razin2020implicit]] — the $2$-by-$2$ matrix completed from the observations $1$, $1$, $0$ at the entries $(1,2)$, $(2,1)$, $(2,2)$ — by [[gradient flow (definition)|gradient flow]] on a [[deep matrix factorization]] of depth $L \ge 2$ with [[balanced initialization of a deep matrix factorization|balanced initialization]], from an initialization whose product matrix has positive determinant. Denote the product matrix at time $t$ by $Q_L(t)$ and its loss by $\ell(t)$. Then for any norm or quasi-norm $\lVert \cdot \rVert$,

$$\lVert Q_L(t) \rVert \ge \kappa \cdot \frac{1}{\sqrt{\ell(t)}} - \vartheta ,$$

where $\kappa := \lVert \varepsilon_1 \varepsilon_1^\top \rVert / (\sqrt{2}\, \gamma)$ and $\vartheta := \max\{\sqrt{2}\, \kappa,\; 8 \gamma^{2} \max_{i,j\in\{1,2\}} \lVert \varepsilon_i \varepsilon_j^\top \rVert\}$, with $\varepsilon_1, \varepsilon_2$ the standard basis and $\gamma \ge 1$ the constant with which $\lVert \cdot \rVert$ satisfies the weakened triangle inequality, while the [[effective rank of a matrix (definition)|effective rank]] $\rho$ and the distance from the infimal rank of the solution set satisfy

$$\rho(Q_L(t)) \le \inf_{V \in \mathcal{S}} \rho(V) + \frac{2\sqrt{12}}{\log 2} \sqrt{\ell(t)}, \qquad \operatorname{dist}(Q_L(t), \mathcal{M}) \le 3\sqrt{2} \, \sqrt{\ell(t)} ,$$

where $\mathcal{S}$ is the solution set, $\mathcal{M}$ the set of matrices of the infimal rank of $\mathcal{S}$, and $\operatorname{dist}$ the Frobenius distance between a matrix and a set. In particular, if $\ell(t) \to 0$, then every norm and quasi-norm tends to infinity, while the effective rank tends to its infimum over the solution set and the distance from the infimal rank to zero.

> [!notation]
> - $\kappa$ — the constant with which the norm lower bounds $1/\sqrt{\ell(t)}$; the source writes it `$a_{\left\|\cdot\right\|}$`. It depends on the norm.
> - $\vartheta$ — the additive constant of the same bound; the source writes it `$b_{\left\|\cdot\right\|}$`. It depends on the norm.
> - $\gamma$ — the constant $\ge 1$ with which the norm satisfies the weakened triangle inequality $\lVert Q_1 + Q_2 \rVert \le \gamma \cdot (\lVert Q_1 \rVert + \lVert Q_2 \rVert)$ for all matrices $Q_1, Q_2$ (the source's `$c_{\left\|\cdot\right\|}$`).
> - $\varepsilon_i$ — the $i$-th standard basis vector of $\mathbb{R}^{2}$, for $i \in \{1, 2\}$; $\varepsilon_i \varepsilon_j^\top$ is the matrix with a $1$ at the $(i, j)$ entry and $0$ elsewhere.
> - $V$ — a matrix of the solution set $\mathcal{S}$; the infimum runs over all of them.
> - $Q_L(t)$ — the product of the $L$ factor matrices at time $t$; the source writes it `$W_{L:1}(t)$`.
> - $\mathcal{S}$ — the solution set of the completion problem: the matrices that attain zero loss.
> - $\mathcal{M}$ — the set of matrices whose rank is the infimal rank of $\mathcal{S}$.
> - $\operatorname{dist}(Q, \mathcal{M})$ — the Frobenius distance from the matrix $Q$ to the set $\mathcal{M}$.

```quote
Suppose we complete the observations in Equation (6) by employing a depth $L\geq 2$ matrix factorization [...] via gradient flow (Equations (4) and (5)). [...] Assume that $\det(W_{L:1}(0))>0$. Then, for any norm or quasi-norm over matrices $\left\|\cdot\right\|$: [...] On the other hand: [...] where $\mathrm{erank}(\cdot)$ stands for effective rank (Definition 1), and $D(\cdot,{\mathcal{M}}_{\mathrm{irank}({\mathcal{S}})})$ represents distance from the infimal rank (Definition 2) of the solution set ${\mathcal{S}}$ (Equation (7)).
```

## Proof

In the source, Subappendix D.5: a dynamical characterization of the singular values of the product matrix shows its determinant keeps its sign, which lower bounds the $(1,1)$ entry by $1/\sqrt{\ell(t)}$; relating that entry to norms, effective rank and distance from the infimal rank gives the bounds.

## Remarks

- The result is for one $2$-by-$2$ completion problem, chosen so that its solution set makes minimizing norms and minimizing rank contradict each other (Proposition 1 of the source); the source extends it to larger dimensions and to perturbed observations in its Appendix C.
- The positive-determinant condition holds with probability one half under a wide class of random initializations (Proposition 3 of [[razin2020implicit]]).
- The source states that the result does not formally refute the minimum nuclear norm conjecture, whose technical assumptions the setting may not satisfy, but that in essence norm minimization cannot explain the implicit regularization of matrix factorization.
- The source writes the effective rank as `\mathrm{erank}` and the distance from the infimal rank as `D(\cdot,\mathcal{M}_{\mathrm{irank}(\mathcal{S})})`; this wiki writes the effective rank $\rho$ ([[Effective rank of a matrix (definition)]]). The infimal rank $\mathrm{irank}(\mathcal{S})$ is the smallest rank that the solution set approaches.
- In Equation (8) the source writes the constants as `$a_{\left\|\cdot\right\|}$` and `$b_{\left\|\cdot\right\|}$`; this page writes them $\kappa$ and $\vartheta$, and keeps the source's definition of both in terms of the basis norms $\lVert \varepsilon_i \varepsilon_j^\top \rVert$ and the weakened-triangle-inequality constant $\gamma$ (footnote 2 of [[razin2020implicit]]).
