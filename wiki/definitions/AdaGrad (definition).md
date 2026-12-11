---
type: definition
kind: procedure
family: optimizer
summary: An optimizer that scales the step in each coordinate by the inverse square root of the sum of the squared gradients seen so far.
axis: algorithm
source: "[[Duchi 2011]]"
locator: "Section 1.1, Equation (1), and Section 3, Algorithm 1"
order: first
adaptive: yes
momentum: none
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: preconditioned
review: draft
---

**AdaGrad** (adaptive gradient) is an optimizer that gives each coordinate of the parameters a step size of its own, set by the square root of the sum of the squared gradients that coordinate has received. With $g_t$ the (sub)gradient of the loss at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], it accumulates the squared gradients in the diagonal matrix

$$G_t = \operatorname{diag}\Bigl(\sum_{s=1}^{t} g_s^2\Bigr),$$

where the square is entrywise, and updates the parameters by

$$\theta_{t+1} = \theta_t - \eta \, \bigl(\delta I + G_t^{1/2}\bigr)^{-1} g_t ,$$

where $\eta$ is the learning rate, $\delta \ge 0$ is a constant that keeps the step finite, and the square root and the inverse are taken entrywise because the matrix is diagonal; in coordinate $j$ the step is $\eta \, g_{t,j} / \bigl(\delta + \sqrt{\sum_{s=1}^{t} g_{s,j}^2}\bigr)$. The source also defines a full-matrix variant, which uses $(\delta I + A_t^{1/2})^{-1}$ with $A_t = \sum_{s=1}^{t} g_s g_s^\top$ in place of the diagonal matrix (Equation (5) and Section 4).

```quote
We also make frequent use of the following two matrices. Let $g_{1:t} = [g_1 \cdots g_t]$ denote the matrix obtained by concatenating the subgradient sequence. [...] We also define the outer product matrix $G_t = \sum_{t=1}^{t} g_t g_t^\top$. [...] The above algorithm is computationally impractical in high dimensions since it requires computation of the root of the matrix $G_t$, the outer product matrix. Thus we specialize the update to

$$x_{t+1} = P_X^{\operatorname{diag}(G_t)^{1/2}}\bigl(x_t - \eta \operatorname{diag}(G_t)^{-1/2} g_t\bigr). \qquad (1)$$

Both the inverse and root of $\operatorname{diag}(G_t)$ can be computed in linear time.
```

> [!notation]
> - $G_t$ — the diagonal preconditioning matrix of AdaGrad at step $t$.
> - $A_t$ — the matrix of accumulated outer products of the gradients in the full-matrix variant: $A_t = \sum_{s=1}^{t} g_s g_s^\top$.
> - $\delta$ — a non-negative constant added to the accumulated second moment so that the step is finite.
> - $s$ — an index over the steps whose gradients have been accumulated into $G_t$.

## Remarks

- The source writes the parameters, and its iterate, as `x`; this note writes them as $\theta$, as the wiki does for the parameters of a model. The source's Equation (1) is the diagonal update with the learning rate $\eta$ and $\delta = 0$; Algorithm 1 adds the constant $\delta$, and the formula above is its composite mirror-descent update with no explicit regularizer.
- The source's `G_t` is the full matrix $A_t$ of outer products, and its diagonal algorithm uses the diagonal matrix $\operatorname{diag}(G_t)$; this note calls that diagonal matrix $G_t$ and the full matrix $A_t$.
- The source projects the iterate onto a closed convex set $X$ after the step. For unconstrained parameters $X = \mathbb{R}^p$ and the projection is the identity, which is the form the formula above writes.
- The diagonal form keeps one number per parameter, the sum of its squared gradients; the full-matrix form keeps the $p \times p$ matrix $A_t$ and is impractical in high dimension, which is why the source specializes to the diagonal (Section 1.1).
- The source's fixed regularizer is part of the objective whose proximal update is solved, not a separate decay applied to the parameters, so the entry records no decoupled weight decay.
- The preconditioner only grows, because each step adds the entrywise square of the gradient to $G_t$; [[AdaGrad]] records the consequences for the limit direction on separable data.
