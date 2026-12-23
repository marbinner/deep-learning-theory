---
type: paper
title: "On the universality of potential well dynamics"
authors: [Terence Tao]
year: 2017
venue: "Dynamics of PDE 14, 219–238"
arxiv: "1707.02389"
summary: "Shows which smooth flows on compact manifolds occur inside the motion of a particle in a potential in some Euclidean space, and uses it to build a potential whose motions carry out any computation."
review: draft
---

## What it shows

A particle in a potential $V$ on $\mathbb{R}^M$ moves by $\ddot u=-\nabla V(u)$. A smooth flow on a compact manifold without points at rest is *embedded* in this system if the manifold can be mapped one-to-one and smoothly into the space of positions and velocities such that its solutions become motions of the particle.

- **Criterion (Theorem 1.6).** A flow can be embedded for some $M$ and some smooth $V$ if and only if it has a *strongly adapted* 1-form. This is a 1-form that is positive on the velocity of the flow and whose change along the flow is the differential of a function (Definition 1.2). The construction uses the embedding theorem of Nash.
- **Examples (Propositions 1.8 and 1.9).** Many flows have such a 1-form, among them each suspension of a diffeomorphism. A flow found by Bryant has none.
- **Computation (Corollary 1.11).** There is one potential for which each Turing machine with each input belongs to a bounded motion that enters a certain open set exactly if the machine halts with a given output. So it is undecidable whether such a motion enters the set.
- The same holds for a nonlinear wave equation on a torus.

## Limits

- The motions have a second derivative in time. In a gradient flow $\dot u=-\nabla V(u)$ nothing comes back to an earlier point, so a flow with periodic solutions cannot be embedded there without an additional variable. The paper does not treat gradient flows.
- The number $M$ comes from the embedding theorem. With Günther's version it is the larger one of $\frac12r(r+5)$ and $\frac12r(r+3)+5$ for a manifold of dimension $r$ (Remark 2.3).
- What is said here was read in version 3 on arXiv, of February 2020: Sections 1 and 2 with the proof of Theorem 1.6. Sections 3 and 4 were not studied.

> [!notation]
> - $V$ — the potential.
> - $u$ — the position of the particle.
> - $M$ — the dimension of its space. The paper writes $m$.
> - $r$ — the dimension of the manifold.
