---
type: definition
kind: property
summary: A local minimum of the training objective whose value is above the infimum of the objective, so that a lower value exists elsewhere.
source: "[[safran2018spurious]]"
locator: "Section 2"
review: draft
---

Let $\mathcal{L}$ be a training objective on the parameters $\theta \in \mathbb{R}^p$. A parameter vector $\theta^\star$ is a **spurious local minimum** when there is an open neighbourhood of $\theta^\star$ such that

$$\mathcal{L}(\theta^\star) \le \mathcal{L}(\theta) \quad\text{for every } \theta \text{ in it} ,$$

and yet $\mathcal{L}(\theta^\star) > \inf_{\theta} \mathcal{L}(\theta)$: the objective is locally smallest at $\theta^\star$ but a lower value exists elsewhere.

```quote
Before we begin, a small note on terminology: When referring to local minima of a function $F$ on Euclidean space, we always mean spurious local minima (i.e., points $\mathbf{w}$ such that $\inf_{\mathbf{w}}F(\mathbf{w})<F(\mathbf{w})\leq F(\mathbf{w}^{\prime})$ for all $\mathbf{w}^{\prime}$ in some open neighborhood of $\mathbf{w}$).
```

## Remarks

- A global minimum is a local minimum but not a spurious one, so the two are not the same set. The definition is about the value of the objective, not about whether an algorithm can reach the point: a spurious local minimum that no training run approaches is still one.
- The point need not be isolated. A network with a symmetry has a whole manifold of equivalent local minima at the same value, and if that value is not the global one then every point of the manifold is spurious.
- [[safran2018spurious]] writes the objective `F` and the parameters `w`; this note writes $\mathcal{L}$ and $\theta$. The source uses the phrase "local minima" for the non-global ones throughout, which is the definition above.
- Whether a landscape has spurious local minima is a different question from whether gradient descent finds one. The first is a property of the objective, the second of the algorithm and its initialization; [[Gradient descent often converges to spurious local minima in two-layer ReLU networks]] is a statement of the second kind.