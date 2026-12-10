---
type: definition
kind: procedure
summary: Gradient flow of the objective of m interacting particles in their joint parameter space; its empirical distribution of positions is a Wasserstein gradient flow of the measure-valued objective.
axis: algorithm
source: "[[chizat2018global]]"
locator: "Definition 2.2"
review: draft
---

A **particle gradient flow** is the gradient flow, in the ordinary sense of [[Gradient flow (definition)]], of the objective $F_m$ of $m$ interacting particles, seen as one point $\mathbf{u}$ of the joint parameter space $\mathcal{W}^m$, where $\mathcal{W}$ is the parameter space of one particle. Each particle feels the others through the empirical distribution of their positions, and the flow moves every particle against the subgradient of $F_m$ at the current positions: the source says the flow is "more precisely, its subgradient flow" because the regularizer of one particle can be non-smooth ([[chizat2018global]], the paragraph before Definition 2.2; the source's term for the flow is "classical gradient flow"). The empirical distribution of the particles, the distribution that puts mass $1/m$ at the position $\mathbf{u}_i(t)$ of each particle $i$ at time $t$, is itself a [[Wasserstein gradient flow]] of the measure-valued objective $F$ ([[chizat2018global]], Proposition B.1), with each particle moving under the velocity field of the flow evaluated at its own position (Proposition 2.3). The subgradient in Definition 2.2 is scaled by $-m$, which is the subgradient relative to the scalar product on the joint space scaled by $1/m$: the source says this normalization "amounts to assigning a mass $1/m$ to each particle and is convenient for taking the many-particle limit $m\to\infty$".

> [!notation]
> - $\mathbf{u}$ — the joint position of the $m$ particles, a point of $\mathcal{W}^m$; $\mathbf{u}_i$ is the position of particle $i$.
> - $\mathcal{W}$ — the parameter space of one particle.
> - $F$ — the measure-valued objective at the distribution $\rho$; $F_m$ is the same objective for the empirical distribution of $m$ particles.
> - $h$ — a time at which the energy decrease of the flow is read.

```quote
A gradient flow for the functional $F_{m}$ is an absolutely [...] path $\mathbf{u}:\mathbb{R}_{+}\to\Omega^{m}$ which satisfies $\mathbf{u}^{\prime}(t)\in-m\,\partial F_{m}(\mathbf{u}(t))$ for almost every $t\geq 0$.
```

## Remarks

- The quote above leaves out the definition of "absolutely continuous" that the source prints as a footnote in the middle of the sentence; the sentence it leaves is the definition of the flow.
- A particle gradient flow exists and is unique for every initialization ([[chizat2018global]], Proposition 2.3), and for almost every $t>0$ its energy decreases at the rate $\frac{\mathrm{d}}{\mathrm{d}h}F_m(\mathbf{u}(h))|_{h=t} = -|\mathbf{u}'(t)|^2$.
- Training a wide network by gradient descent is what the particle gradient flow idealizes: the source calls the method "an idealization of the usual way to train neural networks with a large hidden layer" ([[chizat2018global]], Abstract). The parameters of the $m$ units are the particles, and the objective $F_m$ couples them only through their empirical distribution. [[The many-particle limit is a Wasserstein gradient flow]] says what happens as $m$ grows.
- The source calls the object a "classical gradient flow" when it wants to distinguish it from the Wasserstein gradient flow of the empirical distribution; the two are linked by Proposition B.1, not the same object. The source writes the joint position as `u` and the parameter space as `\Omega`; this note writes the space as $\mathcal{W}^m$, as [[The many-particle limit is a Wasserstein gradient flow]] does.
