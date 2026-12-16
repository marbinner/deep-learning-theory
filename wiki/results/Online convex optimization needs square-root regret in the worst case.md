---
type: result
summary: "On a bounded closed convex feasible set of diameter D, every online algorithm has a sequence of linear losses with gradients bounded by G whose regret is at least sqrt(2) G D sqrt(T) over 4."
rigor: proved
kind: theorem
provenance: published
source: "[[orabona2019online]]"
locator: "Theorem 5.1"
assumes: ["[[Bounded convex feasible set]]", "[[Bounded subgradients of the online losses]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]"]
shows: []
quantity: ["[[Regret of an online optimizer]]"]
about: ["[[Online learning and regret]]"]
review: draft
---

Let $\mathcal{C}$ be a nonempty bounded closed convex feasible set of diameter $D$ ([[Bounded convex feasible set]]), and let $\mathcal{A}$ be any online algorithm, possibly randomized, that chooses points $\theta_t \in \mathcal{C}$. Then for every integer $T \ge 0$ there exists a sequence of linear losses $\ell_t(\theta) = \langle g_t, \theta \rangle$ with subgradient norm $\lVert g_t \rVert \le G$ for all $t$ ([[Bounded subgradients of the online losses]]) and a comparator $u \in \mathcal{C}$ such that

$$\sum_{t=1,\dots,T} \ell_t(\theta_t) - \sum_{t=1,\dots,T} \ell_t(u) \ge \frac{\sqrt{2}}{4} G D \sqrt{T} .$$

Consequently the worst-case [[Regret of an online optimizer|regret]] $\mathcal{R}_T$ of every algorithm on this feasible set is at least $\frac{\sqrt{2}}{4} GD\sqrt{T}$.

```quote
#### Theorem 5.1 .

Let $\mathcal{V}\subset\mathbb{R}^{d}$ be any non-empty bounded closed convex subset. Let $D=\sup_{\boldsymbol{v},\boldsymbol{w}\in\mathcal{V}}\|\boldsymbol{v}-\boldsymbol{w}\|_{2}$ be the diameter of $\mathcal{V}$. Let $\mathcal{A}$ be any (possibly randomized) algorithm for OLO on $\mathcal{V}$. Let $T$ be any non-negative integer. Then, there exists a sequence of vectors $\boldsymbol{g}_{1},\dots,\boldsymbol{g}_{T}$ with $\|\boldsymbol{g}_{t}\|_{2}\leq L$ and $\boldsymbol{u}\in\mathcal{V}$ such that the regret of algorithm $\mathcal{A}$ satisfies

$$\operatorname{Regret}_{T}(\boldsymbol{u})=\sum_{t=1}^{T}\langle\boldsymbol{g}_{t},\boldsymbol{x}_{t}\rangle-\sum_{t=1}^{T}\langle\boldsymbol{g}_{t},\boldsymbol{u}\rangle\geq\frac{\sqrt{2}LD\sqrt{T}}{4}~.$$
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $D$ — the diameter of the feasible set: an upper bound on the distance between any two of its points.
> - $G$ — the bound on the norm of the gradient or subgradient of every online loss.
> - $T$ — the number of steps of the run.
> - $u$ — the fixed comparator point in the feasible set.
> - $\mathcal{A}$ — the online algorithm whose regret is lower-bounded by the theorem.
> - $a$ — one of two points of the feasible set at distance $D$ in the proof.
> - $v$ — the other point of the feasible set at distance $D$ in the proof.
> - $z$ — the unit vector along the line from $v$ to $a$, $z = (a - v)/D$, in the proof.
> - $\varepsilon_t$ — independent Rademacher signs taking the values $\pm 1$, drawn in the proof.

## Proof

The source proves the lower bound in Section 5.1 by the probabilistic method. Pick two points $a, v \in \mathcal{C}$ at distance $D$ and let $z = (a - v)/D$; draw independent Rademacher random variables $\varepsilon_t$ and consider the random linear losses with gradients $g_t = G \varepsilon_t z$. For any algorithm, the expected regret against the better of $a$ and $v$ is at least $\frac{GD}{2}\mathbb{E}\lvert\sum_{t=1,\dots,T} \varepsilon_t\rvert$, which is at least $\frac{\sqrt{2}}{4} GD\sqrt{T}$; hence some realization of the signs gives a sequence of gradients with the stated regret.

## Remarks

- The lower bound is for online linear optimization on a bounded closed convex set, which is a special case of [[Online convex optimization]] because linear functions are convex. It therefore applies to every online convex optimization algorithm on such a set.
- The lower bound is worst-case: it asserts the existence of a hard sequence for each algorithm, not that every sequence is hard, and it allows the algorithm to be randomized.
- Together with [[Online gradient descent achieves square-root regret]], which gives an upper bound of $\frac{3}{2}GD\sqrt{T}$, the theorem shows that the square-root dependence on $T$ is optimal up to constant factors for convex losses on a bounded set.
- The source writes the feasible set as `\mathcal{V}`, the gradient bound as `L` and the point chosen by the algorithm as `\boldsymbol{x}_t`; this note writes $\mathcal{C}$, $G$ and $\theta_t$, following the wiki's notation.
