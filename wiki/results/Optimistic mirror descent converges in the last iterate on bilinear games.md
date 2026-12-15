---
type: result
summary: On a bilinear zero-sum game with a matrix of spectral norm at most one, optimistic mirror descent with a small constant step size converges in the last iterate to a neighborhood of the equilibrium set.
rigor: proved
kind: theorem
provenance: published
source: "[[daskalakis2018training]]"
locator: "Theorem 1, proved in Appendix D"
assumes: ["[[Two-player zero-sum game]]", "[[The bilinear game matrix has spectral norm at most one]]", "[[Optimistic mirror descent]]", "[[Optimistic mirror descent is initialized in the ranges of the game matrix]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [data, target, architecture]
about: ["[[Cycles in the space of distributions]]", "[[Min-max optimization]]"]
review: draft
---

Consider the bilinear zero-sum game $\min_s\max_r s^\top A r$ of [[Two-player zero-sum game|two-player zero-sum games]], where $\lVert A\rVert\le 1$ where the two players' parameters are vectors. Run [[Optimistic mirror descent]] with predictor equal to the previous gradient, a constant step size $\eta$, and an initialization satisfying [[Optimistic mirror descent is initialized in the ranges of the game matrix]], with $\eta<1/(3\gamma^2)$ where $\gamma=\lVert(AA^\top)^+\rVert$ and $X^+$ is the generalized inverse. Let

$$\Delta_t=\lVert A^\top s_t\rVert_2^2+\lVert A r_t\rVert_2^2.$$

Then the OMD iterates satisfy

$$\Delta_1=\Delta_0\ge\frac{1}{(1+\eta)^2}\Delta_2, \qquad \Delta_t\le\left(1-\frac{\eta^2}{\gamma^2}\right)\Delta_{t-1}+16\eta^3\Delta_0\quad (t\ge 3),$$

so $\Delta_t\to O(\eta\gamma^2\Delta_0)$. In particular, as $t\to\infty$, the last iterate of OMD is within $O(\sqrt{\eta}\,\gamma\sqrt{\Delta_0})$ of the equilibrium set: the pairs with $A^\top s=0$ and $A r=0$.

```quote
#### Theorem 1 (Last Iterate Convergence of OMD) .

Consider the dynamics of Eq. (15) and (16) and any initialization ${1\over 2}x_{-1}=x_{0}\in\mathcal{R}(A)$, and ${1\over 2}y_{-1}=y_{0}\in\mathcal{R}(A^{T})$. Let also

$$\gamma=\left\|\left(AA^{T}\right)^{+}\right\|,$$

where for a matrix $X$ we denote by $X^{+}$ its generalized inverse and by $||X||$ its spectral norm. Suppose that $\|A\|\equiv\lambda_{\infty}\leq 1$
and that $\eta$ is a small enough constant satisfying $\eta<1/(3\gamma^{2})$. Letting $\Delta_{t}=\left|\left|{A^{T}x_{t}}\right|\right|^{2}_{2}+\left|\left|{Ay_{t}}\right|\right|^{2}_{2}$, the OMD dynamics satisfy the following:

$\displaystyle\Delta_{1}=\Delta_{0}\geq{1\over(1+\eta)^{2}}\Delta_{2}$

$\displaystyle\forall t\geq 3:~~$
$\displaystyle\Delta_{t}\leq\left(1-{\eta^{2}\over\gamma^{2}}\right)\Delta_{t-1}+16\eta^{3}\Delta_{0}.$

In particular, $\Delta_{t}\rightarrow O(\eta\gamma^{2}\Delta_{0})$, as $t\rightarrow+\infty$, and for large enough $t$, the last iterate of OMD is within $O(\sqrt{\eta}\cdot\gamma\sqrt{\Delta_{0}})$ distance from the space of equilibrium points of the game, where $\sqrt{\Delta_{0}}$ is the distance of the initial point $(x_{0},y_{0})$ from the equilibrium space, and where both distances are taken with respect to the norm $\sqrt{x^{T}AA^{T}x+y^{T}A^{T}Ay}$.
```

> [!notation]
> - $s_t$ — the minimizing player's parameters at step $t$; the source writes them `x_t`.
> - $r_t$ — the maximizing player's parameters at step $t$; the source writes them `y_t`.
> - $A$ — the matrix of the bilinear game.
> - $\gamma$ — $\lVert(AA^\top)^+\rVert$, the norm of the generalized inverse of $AA^\top$.
> - $\Delta_t$ — the squared norm of the two players' current gradients, as displayed.

## Proof

The source proves Theorem 1 in Appendix D by analysing the two-step linear recursion of the bilinear dynamics and showing the displayed recurrence for $\Delta_t$; the contraction term $(1-\eta^2/\gamma^2)$ drives $\Delta_t$ to $O(\eta\gamma^2\Delta_0)$, which bounds the distance of the last iterate from the equilibrium set.

## Remarks

- The theorem is about last-iterate convergence, not time-averaged convergence: the average of gradient descent's iterates can approach an equilibrium even when the last iterate cycles, and the source motivates OMD as a way to make the last iterate converge.
- The theorem applies to bilinear zero-sum games, not to the nonlinear two-network game of a deep GAN; the source presents it as theoretical evidence for training Wasserstein GANs with optimistic updates.
- In Appendix D the source extends the result to bilinear games with linear terms, and in Appendix D.3 proves Proposition 1: gradient descent on $\min_s\max_r s^\top r$ diverges from every nonzero initialization.
- The source writes the players' vectors as `x`, `y` and the weights as `w`, `\theta`; this note writes $s,r$, as in [[Optimistic mirror descent]] and [[The bilinear game matrix has spectral norm at most one]].
