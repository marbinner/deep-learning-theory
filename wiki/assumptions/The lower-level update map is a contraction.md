---
type: assumption
summary: For every outer variable, the lower-level update map of the bilevel problem is a contraction in the inner variable, with a constant below one.
axis: algorithm
source: "[[grazzi2020iteration]]"
locator: "Assumption B"
review: draft
---

In a [[Bilevel problem]] with lower-level update map $\Phi$, the map $\Phi(\cdot, \nu)$ is a **contraction** in the inner variable for every outer variable $\nu$: there is $q_\nu \in (0, 1)$ with

$$\lVert \Phi(v, \nu) - \Phi(v', \nu) \rVert \leq q_\nu \, \lVert v - v' \rVert \quad \text{for all } v, v'.$$

The inner iterates $v_t(\nu) = \Phi(v_{t-1}(\nu), \nu)$ then converge to the unique inner solution at the geometric rate $q_\nu^t$. When the lower level minimizes a loss $r(\cdot, \nu)$ and the update is gradient descent with step $a(\nu)$, this holds when $r(\cdot, \nu)$ is $\mu_r(\nu)$-strongly convex and $L_r(\nu)$-smooth, with $q_\nu = \frac{\kappa(\nu) - 1}{\kappa(\nu) + 1}$ for the condition number $\kappa(\nu) = L_r(\nu) / \mu_r(\nu)$ and the step $a(\nu) = \frac{2}{\mu_r(\nu) + L_r(\nu)}$.

> [!notation]
> - $q_\nu$ — the contraction constant of the lower-level update map at the outer variable $\nu$; the source writes it `q_\lambda`.
> - $\kappa$ — a condition number: the ratio of the smoothness to the strong convexity of the inner loss; the source writes it `\kappa(\lambda)`.
> - $\mu$ — a strong-convexity constant of the inner loss, written $\mu_r(\nu)$ here; the source writes it `\mu_\ell(\lambda)`. This wiki uses $\mu$ for the curvature lower bound of an objective.
> - $a$ — the step size of the inner gradient descent, a function of the outer variable, written $a(\nu)$; the source writes it `\alpha(\lambda)`.

```quote
#### Assumption B . For every $\lambda\in\Lambda$, $\Phi(\cdot,\lambda)$ is a contraction with constant $q_{\lambda}\in(0,1)$. [...] In the setting of the bilevel optimization problem (2), suppose that for every $\lambda\in\Lambda$, $\ell(\cdot,\lambda)$ is $\mu_{\ell}(\lambda)$-strongly convex and $L_{\ell}(\lambda)$-Lipschitz smooth for some continuously differentiable functions $\mu_{\ell}\colon\Lambda\to\mathbb{R}_{++}$, and $L_{\ell}\colon\Lambda\to\mathbb{R}_{++}$. Set $\kappa(\lambda)=L_{\ell}(\lambda)/\mu_{\ell}(\lambda)$, $\alpha(\lambda)=\frac{2}{\mu_{\ell}(\lambda)+L_{\ell}(\lambda)},\ \text{and}\ q_{\lambda}=\frac{\kappa(\lambda)-1}{\kappa(\lambda)+1}.$ [...] Then, $\Phi(w,\lambda)=w-\alpha(\lambda)\nabla_{1}\ell(w,\lambda)$ is a contraction w.r.t. $w$ with constant $q_{\lambda}$.
```

## Remarks

- Contraction is stronger than the plain assumptions that the inner solution exists and is unique: the source shows (its Lemma 2.2) that contraction implies a unique fixed point and invertibility of $I - \partial_1 \Phi$, with $\lVert (I - \partial_1 \Phi)^{-1} \rVert \leq \frac{1}{1 - q_\nu}$.
- The constant approaches $1$ as the inner condition number grows, so the geometric rate degrades for ill-conditioned inner problems; accelerated inner solvers can be written as contractions in a suitable norm, which the source notes.
- Equilibrium models with contractive transition functions, such as contractive recurrent networks, satisfy the assumption by construction.