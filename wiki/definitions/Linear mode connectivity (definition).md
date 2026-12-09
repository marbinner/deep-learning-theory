---
type: definition
kind: property
aliases: [LMC, Stability to SGD noise]
summary: "Two trained networks are linearly mode connected when the error barrier between them is near zero: the straight line segment joining them does not raise the error above the endpoints."
source: "[[frankle2020linear]]"
locator: "Section 2, under Linear mode connectivity"
about: ["[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]"]
review: draft
---

Two trained networks with parameters $\theta_1, \theta_2 \in \mathbb{R}^p$ are **linearly mode connected** when the [[Error barrier|error barrier]] $h$ of the straight line segment between them is near zero: the error along the segment does not rise above the errors of the two endpoints by more than a small margin. [[frankle2020linear]] calls two networks mode connected when some path between them has error barrier near zero, and linearly mode connected when this holds along the straight line; for its instability analysis it calls the network stable to SGD noise when the two trained copies are linearly mode connected, which it takes empirically to mean that the instability along the linear path is below 2%, a margin that accounts for noise and matches the increases in error along the paths found in earlier work.

```quote
Two networks $W_{1}$ and $W_{2}$ are mode connected if there exists a path between them along which the error barrier height $\approx 0$ (Draxler et al., 2018; Garipov et al., 2018). They are linearly mode connected if this is true along the linear path. [...] Empirically, we consider instability $<$ 2% to be stable; this margin accounts for noise and matches increases in error along paths found by Draxler et al. (2018, Table B.1) and Garipov et al. (2018, Table 2).
```

## Remarks

- The source writes the parameters as `W_1` and `W_2` and the two criteria as mode connected when the error barrier height `$\approx 0$` and stable when the instability is `$< 2\%$`.
- Linear mode connectivity is a property of a pair of parameter vectors and of a choice of error, and what [[frankle2020linear]] takes for it is an error barrier height $\approx 0$; a barrier below 2% is what it takes to make a network stable to SGD noise. What the straight line between independently initialized networks does is reported in [[Networks trained from different initializations are not linearly connected]] and [[Independently trained networks are joined by curves of nearly constant loss]].
- The barrier is computed on 30 evenly spaced values of the interpolation parameter in [[frankle2020linear]]; [[altintas2023disentangling]] evaluates it at 11 equidistant values of the mixing parameter and defines the normalized barrier $\bar{\mathcal{B}}$, the barrier divided by the mean endpoint test accuracy; it calls a model linearly mode-connected when two runs of SGD from the same random initialization exhibit a barrier below 0.02.
