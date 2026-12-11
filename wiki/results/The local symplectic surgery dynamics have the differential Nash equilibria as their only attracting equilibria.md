---
type: result
summary: In a two-player zero-sum game whose critical points are hyperbolic, the adjusted flow of local symplectic surgery is attracted exactly to the differential Nash equilibria, and its two-timescale implementation tracks that flow.
rigor: proved
kind: theorem
provenance: published
source: "[[mazumdar2019finding]]"
locator: "Theorem 5, Lemma 6 and Theorem 7"
assumes: ["[[Two-player zero-sum game]]", "[[Local symplectic surgery]]"]
about: ["[[Min-max optimization]]"]
independent-of: [data, target, initialization, regime]
models: []
architectures: []
review: draft
---

Let $F$ be the value of a [[Two-player zero-sum game|two-player zero-sum game]] in the strategies $u \in \mathbb{R}^{\mathrm{du}}$ and $v \in \mathbb{R}^{\mathrm{dv}}$, write $q = (u, v)$, and let $\omega$ and $J$ be its gradient field and its Jacobian, with $\kappa$ the regularizing function of the algorithm below. Assume that $F$ is three times continuously differentiable, that $F$ and $\omega$ are Lipschitz, that every critical point of $\omega$ is hyperbolic (its Jacobian $J$ has no purely imaginary eigenvalue), and that $\omega(q)$ is never mapped by $J^{\top}(J^{\top}J + \kappa)^{-1}J^{\top}$ to exactly minus itself. Then the locally asymptotically stable equilibria of the adjusted flow are exactly the differential Nash equilibria of the game, and at its critical points the Jacobian of the flow is symmetric, so it has only real eigenvalues and does not oscillate near them. The two-timescale algorithm of [[Local symplectic surgery]], run with unbiased estimates of its two updates and step sizes of the two time scales whose ratio tends to zero, converges almost surely to the set where the fast variable solves its least-squares problem, and its slow variable tracks a trajectory of the adjusted flow, on the event that the iterates stay bounded.

```quote
Under Assumption 1 and if $J^{T}(z)\left(J^{T}(z)J(z)+\lambda(z)\right)^{-1}J^{T}(z)\omega(z)\neq-\omega(z)\ \ \forall\ \ z\in\mathbb{R}^{d}$, the continuous-time dynamical system $\dot{z}=-h(z)$ satisfies:

- •

$z$ is a LASE of $\dot{z}=-h(z)$ $\iff$ $z$ is a differential Nash equilibrium of the game $\{(f,-f),\mathbb{R}^{d}\}$.

- •

If $z$ is a critical point of $\dot{z}=-h(z)$, then the Jacobian of $h$ at $z$ has real eigenvalues.
```

## Proof

In the source, Theorem 5, with Lemma 6 and Theorem 7 for the two-timescale implementation. The proof of Theorem 5 shows first that the adjusted flow and the gradient flow have the same critical points, then that at a critical point the adjustment cancels the antisymmetric part of the Jacobian, leaving a symmetric one whose eigenvalues are positive exactly where both players' Hessian blocks have the signs of a differential Nash equilibrium. The tracking of Lemma 6 and Theorem 7 is the stochastic-approximation argument of Benaïm (1999) and Borkar (2008), which the source invokes on the event that the iterates stay bounded.

## Remarks

- The source states the theorem for its flow, equation (4) of its Section 3, with `z` the strategy pair, `f` the value, `J^T` the transposed Jacobian and `\lambda` its regularizing function; this note writes $q$, $\omega$, $J$ and $\kappa$ for the strategy pair, the gradient field, the Jacobian and the regularizing function, as in [[Local symplectic surgery]]. LASE is its name for a locally asymptotically stable equilibrium: a critical point at which every eigenvalue of the Jacobian has strictly positive real part.
- The statement is local to equilibria: the source's discussion notes that the algorithm can converge to limit cycles elsewhere in the space, and that the existence of local Nash equilibria is assumed. The non-degeneracy condition on the adjustment ensures that the adjustment does not create new critical points; the source notes that a time-varying version of the flow (its Appendix A) drops it.
- The theorem says what the adjusted dynamics are attracted to. It does not say that a run reaches a differential Nash equilibrium, nor how fast: the tracking is on the bounded-iterate event, and the step sizes of Assumption 2 are the usual stochastic-approximation ones.
