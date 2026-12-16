---
type: definition
kind: object
summary: A zero-sum minimax game whose payoff is bilinear in two strategy vectors with random coupling matrix and linear terms of zero mean.
axis: objective
source: "[[li2022convergence]]"
locator: "Section 1, Eq. (1)"
uses: ["[[Two-player zero-sum game]]"]
review: draft
---

A **stochastic bilinear game** is the minimax problem

$$\min_{u}\max_{v}\;u^\top\mathbb{E}_{\xi}[A_{\xi}]v+u^\top\mathbb{E}_{\xi}[g_{\xi}]+\mathbb{E}_{\xi}[h_{\xi}^\top]v,$$

where $A_{\xi}$ is a random coupling matrix, $g_{\xi}$ and $h_{\xi}$ are random intercept vectors with zero mean, and there is a random sample index $\xi$. The Nash equilibrium of this formulation is the origin when the intercepts are centered as in the source: $\mathbb{E}[g_{\xi}]=0$ and $\mathbb{E}[h_{\xi}]=0$. The source assumes the expected coupling matrix $A=\mathbb{E}[A_{\xi}]$ is nonsingular.

```quote
In the current paper, we study the general stochastic bilinear minimax optimization problem, also known as the bilinear saddle-point problem,

$$\min_{\mathbf{x}}\max_{\mathbf{y}}~\mathbf{x}^{\top}{\mathbb{E}}_{\xi}[\mathbf{B}_{\xi}]\mathbf{y}+\mathbf{x}^{\top}{\mathbb{E}}_{\xi}[\mathbf{g}^{\mathbf{x}}_{\xi}]+{\mathbb{E}}_{\xi}[(\mathbf{g}^{\mathbf{y}}_{\xi})^{\top}]\mathbf{y}\,,$$

(1)

where the index $\xi$ denotes the randomness associated with stochastic sampling.
Following standard practice we assume that the expected coupling matrix $\mathbf{B}={\mathbb{E}}[\mathbf{B}_{\xi}]$ is nonsingular, and that the intercept vectors $\mathbf{g}^{\mathbf{x}}_{\xi}$ and $\mathbf{g}^{\mathbf{y}}_{\xi}$ have zero mean:
${\mathbb{E}}[\mathbf{g}^{\mathbf{x}}_{\xi}]=\mathbf{0}_{n}$ and ${\mathbb{E}}[\mathbf{g}^{\mathbf{y}}_{\xi}]=\mathbf{0}_{m}$.
Thus the Nash equilibrium point is $[\mathbf{x}^{*};\mathbf{y}^{*}]=[\mathbf{0}_{n};\mathbf{0}_{m}]$.
```

> [!notation]
> - $u$, $v$ — the minimizer's and maximizer's strategy vectors; the source writes `\mathbf{x}` and `\mathbf{y}`.
> - $A$ — the random coupling matrix at sample $\xi$ (with mean $A$ when no subscript is written); the source writes `\mathbf{B}_{\xi}`.
> - $g$ — the minimizing player's random intercept vector.
> - $h$ — the maximizing player's random intercept vector.
> - $\xi$ — the random sample index.

## Remarks

- The finite-sum version replaces the expectation over $\xi$ by an average over $n$ terms; this is the setting of the experiments and counterexamples of [[chavdarova2019reducing]], and of the finite-sum stochastic variational inequalities of [[yoon2026same]].
- The game is a [[Two-player zero-sum game]] with a constrained functional form; when $u,v$ are one-dimensional and all intercepts vanish, it is the bilinear game $\min_u\max_v uv$ used by [[gidel2019variational]].
