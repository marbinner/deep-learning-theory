---
type: definition
kind: quantity
summary: The time at which the leading approximation to one neuron's gradient flow on the tetrahedron diverges, computed from its four starting parameters.
assumes: ["[[Tetrahedral inputs with unit labels]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

The **growth time** $T(\xi)$ is the time to divergence of the following approximation to the motion of one neuron on the [[Tetrahedral inputs with unit labels|tetrahedron]]. Its four coordinates are the output weight followed by the three input weights. In scaled time $\tau$, start at $q(0)=\xi \in \mathbb{R}^4$ and follow

$$\frac{\mathrm{d}q_k}{\mathrm{d}\tau}=c\prod_{j\ne k} q_j,\qquad c=\frac{2}{\sqrt{3}},\qquad k=1,\dots,4.$$

For a start with nonzero entries and a unique smallest absolute entry, let $k$ index that entry. Let $u_0$ be $|\xi_k|$ with the sign of the product of all four entries. Then

$$T(\xi)=\frac{1}{c}\int_{u_0}^{\infty}\frac{\mathrm{d}u}{\prod_{j\ne k}\sqrt{u^2+\xi_j^2-\xi_k^2}}.$$

> [!notation]
> - $T$ — time to divergence of the leading equation for one neuron.
> - $\xi$ — the four starting parameters of one neuron before multiplication by the initialization scale.
> - $q$ — the four parameters in the leading equation after division by the initialization scale.
> - $\tau$ — time in the leading equation, equal to training time multiplied by the square of the initialization scale.
> - $c$ — coefficient of the product of the three input weight coordinates in the average cubic response on the tetrahedron.
> - $u$ — the coordinate of smallest initial magnitude multiplied by the fixed sign of the product of the other three.

## Derivation

All four squared coordinates have derivative $2c\prod_j q_j$. Hence $q_j^2-q_k^2=\xi_j^2-\xi_k^2>0$ for each $j\ne k$, and those three coordinates keep their signs. Multiplying $q_k$ by the sign of their product gives $u$ with derivative $c\prod_{j\ne k}\sqrt{u^2+\xi_j^2-\xi_k^2}$. Integration gives the formula. The integrand stays finite through zero and decays as $u^{-3}$ at infinity.

For any $\rho>0$, substituting $\rho u$ in the integral gives $T(\rho \xi)=T(\xi)/\rho^2$. This lets one change the growth time while keeping the direction fixed. Divergence here refers only to the leading equation.

> [!notation]
> - $\rho$ — a positive multiplier of all four starting parameters of a neuron.
