---
type: paper
title: "Phase diagram of Stochastic Gradient Descent in high-dimensional two-layer neural networks"
authors: [Rodrigo Veiga, Ludovic Stephan, Bruno Loureiro, Florent Krzakala, Lenka Zdeborová]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022), 23244-23255"
arxiv: "2202.00293"
doi: 10.52202/068431-1689
summary: "Scales the learning rate and the width of a two-layer network with the input dimension, proves how fast one-pass SGD approaches its limit equations, and sorts the scalings by whether noise stops learning."
review: draft
---

## What it shows

A two-layer network with $m$ units learns a two-layer teacher from Gaussian inputs by one-pass SGD. The learning rate and the width are both powers of the input dimension.

- **Theorem 3.1**: over a fixed time horizon $T$, the expected largest deviation of the overlaps from the solution of the limit equations is at most $\mathrm{e}^{CT} \log(m) \sqrt{\delta_t}$, where one step advances the time by $\delta_t$. The time step is at least of the order of $\eta/(md)$ and of $\eta^2/(m^2 d)$.
- **Section 3 and Figure 1**: if the ratio $\eta/m$ goes to zero with the dimension, the noise of single examples disappears from the limit equations, and the risk can go to zero even with label noise. If the ratio stays constant, the risk ends on a plateau set by the label noise. If it grows more slowly than $\sqrt d$, the noise dominates. If it grows faster, the theorem gives no limit equations.

> [!notation]
> - $T$ — the time horizon.
> - $C$ — a constant that does not depend on the dimension.
> - $\delta_t$ — the time that one step of SGD counts for.

## Limits

- The horizon is fixed while the dimension grows, and the bound grows exponentially with it.
- The theorem assumes that the right-hand side of the limit equations is Lipschitz. The paper checks this for the error function. For ReLU units it fails where two units become parallel.
