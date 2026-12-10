---
type: assumption
summary: One unit of the network is updated at a time, to the sign of the field that the other units and the stored patterns give it, so that the energy decreases at every update.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[krotov2016dense]]"
locator: "Eq. (4)"
review: draft
---

A network with binary states $s_i \in \{-1, +1\}$ and stored patterns $\xi^\mu \in \{-1, +1\}^N$ is updated **asynchronously with sign updates**: one unit is updated at a time, to

$$s_i^{\text{new}} = \mathrm{sign}\!\left[ \sum_{\mu=1}^{M} \left( F\!\left( \xi^\mu_i + \sum_{j \ne i} \xi^\mu_j s_j \right) - F\!\left( -\xi^\mu_i + \sum_{j \ne i} \xi^\mu_j s_j \right) \right) \right] ,$$

where $F$ is the interaction function of the energy. The argument is the difference of the two energies of the configuration with unit $i$ off and on, so the energy of the whole configuration does not increase at an update.

> [!notation]
> - $N$ — the number of neurons of the network.
> - $M$ — the number of stored patterns of the network.
> - $F$ — the interaction function of the energy of the dense associative memory: the function of the field that the energy sums over the patterns.
> - $s_i$ — the state of unit $i$ of a network with binary states: $+1$ or $-1$.
> - $\xi^\mu$ — stored pattern $\mu$ of the network: a vector in $\{-1, +1\}^N$; $\xi^\mu_i$ is its $i$th component.
> - $\mu$ — an index over the stored patterns.
> - $\mathrm{sign}$ — the sign function: $+1$ on a positive argument, $-1$ on a negative one, and $0$ or either sign at $0$; the source uses `Sign`.
> - $J_{ij}$ — the weight between units $i$ and $j$ of a classical Hopfield network: the outer product of the stored patterns. The sources write it with or without the $1/N$ factor ([[krotov2016dense]], Eq. (1): `T_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j`; [[demircigil2017model]]: `J_{ij} = \sum_\mu \xi^\mu_i\xi^\mu_j`); the $1/N$ normalization is a matter of convention.

```quote
We use asynchronous updates flipping one unit at a time. The update rule is: $\sigma^{(t+1)}_{i}=Sign\bigg[\sum\limits_{\mu=1}^{K}\bigg(F\Big(\xi_{i}^{\mu}+\sum\limits_{j\neq i}\xi^{\mu}_{j}\sigma^{(t)}_{j}\Big)-F\Big(-\xi_{i}^{\mu}+\sum\limits_{j\neq i}\xi^{\mu}_{j}\sigma^{(t)}_{j}\Big)\bigg)\bigg],$ [...] The argument of the sign function is the difference of two energies. [...] This rule means that the system updates a unit, given the states of the rest of the network, in such a way that the energy of the entire configuration decreases.
```

## Remarks

- The source states this update rule for the dense associative memory with interaction function $F$ ([[krotov2016dense]], Eq. (4)); [[demircigil2017model]] take the same rule as the dynamics of the generalized Hopfield model, Eq. (1) of that paper, with $F$ any smooth function.
- With $F(x) = x^2$ the argument of the sign is proportional to the field $\sum_{j \ne i} \sum_\mu \xi^\mu_i \xi^\mu_j s_j$ of the classical Hopfield network ([[demircigil2017model]], Section 1), so this update contains the classical asynchronous update as its quadratic case.
- The source of this note gives the energy of the standard model of associative memory — the classical Hopfield network — with the outer-product weights $J_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$ and no $1/N$ factor ([[krotov2016dense]], Eq. (1), where the source writes `T_{ij}`); the $1/N$ normalization is a matter of convention.
- The dense associative memory of [[krotov2016dense]] can also be updated many times; the modern Hopfield network of [[ramsauer2020hopfield]] instead uses one update of the whole state, see [[Modern Hopfield update]].