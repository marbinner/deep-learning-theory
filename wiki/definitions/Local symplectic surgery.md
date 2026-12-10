---
type: definition
kind: procedure
summary: A two-timescale iteration on the strategy pair and an auxiliary vector that tracks the adjusted symplectic flow of a two-player zero-sum game without inverting the Jacobian.
axis: algorithm
source: "[[mazumdar2019finding]]"
locator: "Section 4, Algorithm 1"
review: draft
---

**Local symplectic surgery** is a two-timescale iteration for finding the local Nash equilibria of a [[Two-player zero-sum game|two-player zero-sum game]] with value $F$. Write $q = (u, v)$ for the two players' strategies together, and let $\omega(q) = (\nabla_u F(q), -\nabla_v F(q))$ be the gradient field whose flow simultaneous gradient descent follows, $J(q)$ its Jacobian, and $\varsigma_n$, $\varpi_n$ step sizes with $\varsigma_n / \varpi_n \to 0$. The iteration carries an auxiliary vector $r$ that runs on the fast time scale and approximates the solution of a regularized least-squares problem, and updates

$$q_{n+1} = q_n - \varsigma_n\,\tfrac{1}{2}\left(\omega(q_n) + J(q_n)^\top r_n\right), \qquad r_{n+1} = r_n - \varpi_n\left(J(q_n)^\top J(q_n)\, r_n - J(q_n)^\top \omega(q_n) + \kappa(q_n)\, r_n\right),$$

with $\kappa$ a twice-continuously differentiable function that is non-negative, bounded, and vanishes exactly where $\omega$ does. Each update needs only Jacobian-vector products, so the per-iteration cost is that of simultaneous gradient descent. The source proves that under its Assumptions 1-3 — the smoothness and hyperbolic critical points of Assumption 1, the step sizes of Assumption 2, and the noise conditions of Assumption 3 — on the event that the iterates stay bounded the fast variable converges almost surely to its least-squares solution and the slow one tracks a trajectory of the adjusted flow ([[mazumdar2019finding]], Lemma 6 and Theorem 7); what that flow is attracted to is the subject of the theorem below.

> [!notation]
> - $q$ — the pair of strategy vectors of the two players, $(u, v)$, in $\mathbb{R}^{\mathrm{du} + \mathrm{dv}}$.
> - $\omega$ — the gradient field of the game: the gradient of $F$ in the minimizing player's variables and minus the gradient in the maximizing player's.
> - $J$ — the Jacobian of $\omega$ with respect to $q$.
> - $r$ — the auxiliary variable of the fast time scale.
> - $\varsigma_n$, $\varpi_n$ — the step sizes of the slow and the fast time scale.
> - $\kappa$ — the regularizing function of the least-squares problem; non-negative, bounded, and zero exactly where $\omega$ is zero.

```quote
The two-timescale approximation to (4) is given by:

$\displaystyle\begin{split}z_{n+1}&=z_{n}-{a_{n}}h_{1}(z_{n},v_{n})\\
v_{n+1}&=v_{n}-b_{n}h_{2}(z_{n},v_{n}),\end{split}$

(6)

where $h_{1}$ and $h_{2}$ are defined as:

$\displaystyle h_{1}(z,v)$
$\displaystyle=\frac{1}{2}\left(\omega(z)+J^{T}(z)v\right)$

$\displaystyle h_{2}(z,v)$
$\displaystyle=J^{T}(z)J(z)v-J^{T}(z)\omega(z)+\lambda(z)v,$

and the sequences of step sizes $\{a_{n}\}_{n=0}^{\infty}$,$\{b_{n}\}_{n=0}^{\infty}$ satisfy the following assumptions:
```

## Remarks

- The source writes the transposes as `J^T` and the strategies as `z = (x, y)`; this note writes $J(q)^\top$ and $q$ for the strategy pair: the source's `x` and `y` are the input and the label throughout the wiki, its `z` a latent vector in the GAN notes, and `w` elsewhere in the source is a weight. The source's `h_1` and `h_2` are the two right-hand sides above, and its $\lambda$ and `v` are here $\kappa$ and $r$, because $\lambda$ names a penalty strength and $v$ a strategy elsewhere.
- The source's Assumption 2 on the step sizes is the usual stochastic-approximation pair: both series $\sum_n \varsigma_n$ and $\sum_n \varpi_n$ diverge, both series of squares converge, and $\varsigma_n / \varpi_n \to 0$, so the fast variable settles before the slow one moves.
- The source's Theorem 7 tracks the adjusted flow on the event that the iterates stay bounded; unbounded trajectories are not covered.
