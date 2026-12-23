---
type: paper
title: "Discrete averaging for discrete time dynamical systems"
authors: [Vassili Gelfreich, Arturo Vieiro]
year: 2026
venue: "Journal of Differential Equations 489 (February 2027), 114843"
arxiv: "2603.10737"
doi: "10.1016/j.jde.2026.114843"
summary: "Shows that an analytic map close to the identity is, up to an exponentially small error with explicit constants, the time-one map of an autonomous differential equation computed from iterates of the map."
review: draft
---

## What it shows

Repeating a map that moves every point only a little looks like following a differential equation in time. The paper builds such an equation from the iterates of the map and bounds the error. It calls the method discrete averaging. For a point $z$ and a map $F$, take the points $z,F(z),F(F(z)),\dots$ and the polynomial in time of degree $k$ that passes through the first $k+1$ of them. Its derivative at time zero is the vector $G_k(z)$ (Eqs. 2 and 3). It is a weighted sum of finite differences (Eqs. 14 and 15):

$$G_k(z)=\sum_{j=1}^{k}\frac{(-1)^{j-1}}{j}\Delta_j(z),\qquad \Delta_0(z)=z,\qquad\Delta_j(z)=\Delta_{j-1}(F(z))-\Delta_{j-1}(z).$$

- **The error is exponentially small** (Theorem 3). Let $F$ be analytic in the complex neighbourhood of size $\delta$ of a set, and let it move no point there by more than $\varepsilon$, with $\varepsilon/\delta\le1/(6\mathrm{e})$. For $2\le k\le\lfloor\delta/(6\mathrm{e}\varepsilon)\rfloor+1$, the flow of $G_k$ after time one differs from $F$ on the set by at most $3\varepsilon\,(6(k-1)\varepsilon/\delta)^k$. For the largest order $k$ that is allowed, the error is at most $3\varepsilon\exp(-\delta/(6\mathrm{e}\varepsilon))$. Lengths are measured by the largest coordinate, and the constants do not contain the dimension of the space.
- **The finite differences are small** (step 2 of the proof of Theorem 3). The proof joins $F$ to the identity by a family of maps and uses the maximum modulus principle in the parameter of the family. For $F$ itself its bound reads $\lVert\Delta_k\rVert\le\varepsilon\,(3(k-1)\varepsilon/\delta)^{k-1}$ on the neighbourhood of size $\delta/3$, for $k\ge2$ with $3(k-1)\varepsilon\le2\delta$.
- For a smooth family of maps that tends to the identity with a parameter, the error of $G_k$ is of the order of the parameter to the power $k+1$ (Theorem 1).
- Near a fixed point where the map agrees with the identity to first order or higher, the error is exponentially small in a negative power of the distance to the point (Theorem 5).
- The authors use the method to find nearly conserved quantities of the Hénon map (Section 2.3), and to show stability for exponentially long times near certain fixed points of symplectic maps (Section 6.1).

> [!notation]
> - $F$ — the map, from a region of a complex space into the same space.
> - $z$ — a point of the space.
> - $G_k$ — the interpolating vector field of order $k$.
> - $\Delta_j$ — the finite difference of order $j$ along the iterates of the map.
> - $\delta$ — the size of the complex neighbourhood in which the map is analytic and close to the identity.
> - $\varepsilon$ — the largest distance by which the map moves a point of that neighbourhood.

## Limits

- The error is not zero. The paper recalls that a map close to the identity is in general not the time-one map of any autonomous equation (Section 1).
- The bound on the finite differences does not fall for ever. It decreases with the order up to about $k=\delta/(3\mathrm{e}\varepsilon)$ and then grows. The paper uses it inside a proof and does not state it as a theorem.
- Theorem 3 is about one application of the map. It does not bound the distance between the iterates and the flow after many steps.
- The map has to be close to the identity in a whole complex neighbourhood, and not only at real points.
- The paper does not mention training or gradient descent, and does not say that the iterates lie near a space of low dimension.

An earlier paper of the authors, arXiv:2411.02190, has a version of Theorem 3 for symplectic maps (its Theorem 5.1), with constants that grow with the dimension. This note describes the arXiv version of March 2026, which was not compared with the published paper.
