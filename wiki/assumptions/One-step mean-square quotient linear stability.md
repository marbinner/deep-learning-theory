---
type: assumption
summary: The linearized quotient stochastic gradient descent map does not increase the expected squared norm of a tangent vector in one step.
axis: algorithm
source: "[[miyagawa2026symmetry]]"
locator: "Definition 2"
review: draft
---

Let $[\theta_\star] \in \mathcal{M}$ be an interpolation solution and let $\mathcal{T}$ be the tangent space of the quotient manifold at $[\theta_\star]$, with inner product given by the quotient metric $g^Q$. For a mini-batch $\mathcal{I}$ of size $B$, let

$$J_{\mathcal{I}} = \operatorname{Id} - \frac{\eta}{B}\sum_{i \in \mathcal{I}} T_i^Q, \qquad T_i^Q = a_i^Q \otimes a_i^Q,$$

be the Jacobian of one quotient SGD step at $[\theta_\star]$, where $\eta$ is the learning rate and $a_i^Q = \nabla^Q \bar f_i([\theta_\star])$ is the quotient gradient of the $i$-th sample output. The point $[\theta_\star]$ is **one-step mean-square quotient linearly stable** if

$$\mathbb{E}\lVert J_{\mathcal{I}} \xi \rVert_{g^Q}^2 \le \lVert \xi \rVert_{g^Q}^2 \qquad \text{for every } \xi \in \mathcal{T},$$

where the expectation is over the random mini-batch $\mathcal{I}$.

> [!notation]
> - $\mathcal{M}$ — the quotient manifold of parameter classes.
> - $\mathcal{T}$ — the tangent space of the quotient manifold at $[\theta_\star]$.
> - $\mathcal{I}$ — a mini-batch of training indices, drawn with replacement.
> - $\operatorname{Id}$ — the identity map on the tangent space.
> - $J_{\mathcal{I}}$ — the Jacobian of one quotient SGD step at $[\theta_\star]$; the source writes `M_I`.
> - $T_i^Q$ — the rank-one operator $a_i^Q \otimes a_i^Q$ at the $i$-th training example.
> - $a_i^Q$ — the quotient gradient of the $i$-th sample output at $[\theta_\star]$.
> - $\xi$ — a tangent vector in $\mathcal{T}$.
> - $Q$ — a superscript marking quotient quantities.
> - $g^Q$ — the fixed Riemannian metric on the quotient manifold.
> - $A_{\mathcal{I}}$ — the average of the rank-one operators over the mini-batch.

```quote
#### Definition 2 (One-step mean-square quotient linear stability)

We say that $[\theta_{\star}]$ is one-step mean-square quotient linearly stable if

$\displaystyle\mathbb{E}\|M_{I_{t}}\xi\|_{g^{Q}}^{2}\leq\|\xi\|_{g^{Q}}^{2}\qquad\text{for all }\xi\in\mathcal{H},$

(5)

where the expectation is over the random mini-batch $I_{t}$.
```

## Remarks

- The source gives the sufficient condition $\lambda_{\max}(A_{\mathcal{I}}) \le 2/\eta$ for every mini-batch, where $A_{\mathcal{I}}$ is the average of the rank-one operators, and says the condition is local near a converged interpolation solution rather than global along a trajectory (Section 4.1).
- The source writes the mini-batch as `I`, the tangent space as `H` (written $\mathcal{T}$ here), and the Jacobian as `M_I`; this wiki writes them $\mathcal{I}$, $\mathcal{T}$ and $J_{\mathcal{I}}$.
