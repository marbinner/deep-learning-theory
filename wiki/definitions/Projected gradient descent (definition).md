---
type: definition
kind: procedure
summary: "Gradient descent on a training objective followed by projection onto a closed constraint set."
axis: algorithm
source: "[[soltanolkotabi2017learning]]"
locator: "Section 3, Eq. (3.2)"
review: draft
---

**Projected gradient descent** on a training objective $\mathcal{L}$ with learning rate $\eta > 0$ and a closed set $\mathcal{K}$ starts from parameters $\theta_0$ and iterates

$$\theta_t = \mathcal{P}_{\mathcal{K}}\big(\theta_{t-1} - \eta \nabla_\theta \mathcal{L}(\theta_{t-1})\big), \qquad t = 1, 2, 3, \dots,$$

where $\mathcal{P}_{\mathcal{K}}$ is the Euclidean projection onto $\mathcal{K}$. It is a gradient descent step followed by a projection back to the constraint set; when $\mathcal{K}$ is the whole parameter space it reduces to [[Gradient descent (definition)|gradient descent]].

```quote
Therefore, projected gradient descent takes the form

$\displaystyle\bm{w}_{\tau+1}=\mathcal{P}_{\mathcal{K}}\left(\bm{w}_{\tau}-\mu_{\tau}\nabla\mathcal{L}(\bm{w}_{\tau})\right),$

(3.2)

where $\mu_{\tau}$ is the step size and $\mathcal{K}=\{\bm{w}\in\mathbb{R}^{d}:\mathcal{R}(\bm{w})\leq R\}$ is the constraint set with $\mathcal{P}_{\mathcal{K}}$ denoting the Euclidean projection onto this set.
```

> [!notation]
> - $\mathcal{K}$ — the closed set onto which each step is projected.
> - $\mathcal{P}_{\mathcal{K}}$ — the Euclidean projection onto $\mathcal{K}$.

## Remarks

- The source writes the iterates as `\bm{w}_\tau` and the step size as `\mu_\tau`; this note writes them $\theta_t$ and $\eta$, as the wiki's notation does. The source's constraint set is described by a regularizer, written `\mathcal{R}`, and a bound `R`.
