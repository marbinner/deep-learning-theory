---
type: assumption
summary: Near the weights that a reflection of parameter space leaves fixed, the reflection changes the loss of every single training example by less than any fixed multiple of the distance to them.
axis: objective
source: "[[chen2023stochastic]]"
locator: "Theorem 3.1"
review: draft
---

Let $Q$ be a symmetric or an orthogonal $p\times p$ matrix, and let $\mathcal{S}=\{\theta: Q\theta=\theta\}$ be the parameters that it leaves fixed. The loss $\ell_i(\theta)$ on every training example $i$ is differentiable and approximately symmetric under $Q$ near $\mathcal{S}$: for every $\varepsilon>0$ there is a $\delta>0$ such that

$$\lvert\ell_i(Q\theta)-\ell_i(\theta)\rvert<\varepsilon\,\operatorname{dist}(\theta,\mathcal{S})\qquad\text{whenever }\operatorname{dist}(\theta,\mathcal{S})<\delta .$$

```quote
Let $Q\in\mathbb{R}^{d\times d}$ be a symmetric ($Q=Q^{\intercal}$) or orthogonal matrix ($QQ^{\intercal}=I_{d}$). [...] the loss function $\ell(\theta;x_{i},y_{i})$, for any $i\in[n]$, is approximately $Q$-symmetric around $A$, i.e., for any $\epsilon>0$, there exists $\delta>0$ such that [...] for any $\theta\in\mathbb{R}^{d}$ satisfying $d(\theta,A)<\delta$ where $d(\theta,A)$ is the Euclidian distance between $\theta$ and $A$
```

> [!notation]
> - $Q$ — the matrix of the symmetry, symmetric or orthogonal.
> - $\mathcal{S}$ — the set of parameters that $Q$ leaves fixed.
> - $\operatorname{dist}(\theta,\mathcal{S})$ — the Euclidean distance from $\theta$ to the nearest point of $\mathcal{S}$.
> - $\varepsilon$, $\delta$ — a small constant, and the distance from $\mathcal{S}$ within which the bound with this constant holds.

## Remarks

- An exact symmetry, $\ell_i(Q\theta)=\ell_i(\theta)$ for all $\theta$, meets the condition. The approximate form is there for activations that are odd only to first order at zero, such as GELU.
- The condition is on **every example by itself**. It holds when $Q$ leaves the function of the network unchanged, as with a permutation of the hidden units. It fails in general when $Q$ only leaves the loss averaged over the data unchanged, as with a symmetry of the distribution of the data.
- [[Loss invariant under a group action on the parameters]] is the exact symmetry of the training loss as a whole, for a group of transformations.
- The source does not state differentiability separately. Its proof uses the gradient.
