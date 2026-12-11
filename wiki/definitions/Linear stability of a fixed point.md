---
type: definition
kind: property
summary: A fixed point of a differentiable map is linearly stable when the linearization around it contracts every direction, and unstable when one direction expands.
source: "[[kadmon2015transition]]"
locator: "Section III.3, Eqs. (22) and (23)"
review: draft
---

Let $F$ be a differentiable map of the state $u$ of a dynamical system, and let $u^\star$ be a [[Fixed point]] of it, $F(u^\star) = u^\star$. The **linear stability** of $u^\star$ is decided by the eigenvalues of the Jacobian $DF(u^\star)$ of $F$ at that point: the fixed point is **linearly stable** when every eigenvalue lies strictly inside the unit circle, so that the linearization contracts every direction, and **linearly unstable** when an eigenvalue lies outside it, so that the linearization expands some direction. A fixed point on the boundary of the two cases — an eigenvalue exactly of modulus one — is decided by the nonlinear terms. The source applies a stability criterion to a continuous-time flow, comparing the real parts of the eigenvalues of its stability matrix with one; see the Remarks.

> [!notation]
> - $F$ — the map of one step of an iterated map, or the flow, of the dynamical system.
> - $u$ — the state of the dynamical system.
> - $u^\star$ — a fixed point of the map: a state that the map leaves where it is.
> - $DF(u^\star)$ — the Jacobian of the map at the fixed point: the matrix of the linearization of the map around it.

```quote
Thus, the fixed points are stable provided the real parts of all eigenvalues
of the $P$ dim matrix $\mathbf{M}$ are all less than $1$. In general,
$\mathbf{M}$ is not symmetric; however, the largest (in absolute
value) of the eigenvalues is real. We will call $\mathbf{M}$ the
stability matrix.
```

## Remarks

- The criterion is linear: it describes what the linearization of the map around the fixed point does to a small perturbation, and it says nothing about perturbations of finite size or about what the dynamics does far from the fixed point.
- The source states the criterion on its stability matrix `\mathbf{M}`, the gain-weighted derivative matrix of its continuous-time dynamics, whose entries are the squared gain times the mean squared derivative of the transfer function (Eq. (23)): the fixed points are stable provided the real parts of all its eigenvalues are less than one (Eqs. (22)–(23)). The matrix is not the Jacobian of a one-step map of the paper; it is a matrix of the linear response of the flow, and the paper does not read it as one.
- The equivalence of the two forms of the criterion — the real parts of the eigenvalues of the stability matrix below one, and the eigenvalues of the Jacobian of a one-step map inside the unit circle, which for a flow $\mathrm{d}u/\mathrm{d}t = f(u)$ reads as the real parts of the eigenvalues of $Df(u^\star)$ being negative — is this wiki's reading of the criterion for the two discretizations of a flow, not a sentence of the source. It is the condition that [[The fixed point of a random recurrent rate network loses stability to chaos when the gain-weighted derivative matrix exceeds one]] applies to a random network, where the matrix is called the stability matrix and written as the source writes `\mathbf{M}`.
- The source writes the transfer function as `\phi`; this wiki writes it $\varphi$, as in [[Random recurrent rate network]].