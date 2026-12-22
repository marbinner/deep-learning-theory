---
type: assumption
summary: "The width and the input dimension have gone to infinity, so that the network is a distribution over output weights and overlaps with the target direction, and all overlaps start at zero."
axis: [regime, initialization]
source: "[[gerbelot2026singular]]"
locator: "Eqs. (2.8) and (2.9), Section 2, and Assumption 1, Section 3"
review: draft
---

The width $m$ and the input dimension $d$ have gone to infinity. A unit is then described by its output weight $a$ and by the overlap $s = \xi^\top w$ of its first-layer weight vector with the target direction $\xi$, and the network by the distribution of the pairs $(a, s)$ over its units. At the start every overlap is zero, as for random directions in a high dimension, and the output weights are bounded and drawn from a distribution with a density.

```quote
the authors of [12] show that, when taking $m,d$ to infinity, the dynamical system (2.6)-(2.7) can be reduced to a set of autonomous ODEs on the variables [...] The initial condition $a(0,\omega),s(0,\omega)$ is a pair of measurable maps such that pushing $\rho$ through them recovers $P_{A}\otimes P_{S}$, and, since $P_{S}$ converges weakly to a point mass at $0$ as $d$ goes to infinity, we have $s(0,\omega)=0$.
```

> [!notation]
> - $a$ — the output weight of a unit.
> - $s$ — the overlap of a unit with the target direction.
> - $\xi$ — the direction of the target, a unit vector.

## Remarks

The source starts from the limiting equations, and takes the passage to the limit from earlier work.
