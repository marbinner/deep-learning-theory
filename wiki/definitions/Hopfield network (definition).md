---
type: definition
kind: object
summary: A network of units that stores patterns as minima of an energy and retrieves them by descending that energy, in its classical binary form and in the modern continuous form.
axis: architecture
aliases: [Hopfield net, associative memory network]
models: ["[[Hopfield network]]"]
source: "[[krotov2016dense]]"
locator: "Section 2, Eq. (1)"
review: draft
---

A **Hopfield network** is an associative memory built from $N$ units — in its classical form binary states $s_i \in \{-1, +1\}$ with a symmetric weight matrix of zero diagonal, in its modern form continuous states in $\mathbb{R}^d$ — in which the patterns to be stored shape the energy and the dynamics of the units descend it to retrieve them.

In its **classical form** ([[krotov2016dense]], Section 2), the network stores $M$ binary patterns $\xi^\mu \in \{-1, +1\}^N$ with weights built as outer products,

$$J_{ij} = \sum_{\mu=1}^{M} \xi^\mu_i \xi^\mu_j \qquad (i \ne j), \qquad J_{ii} = 0 ,$$

with the $1/N$-free weight of the source and the zero diagonal this wiki's convention, and energy

$$E = -\frac{1}{2} \sum_{i,j} J_{ij}\, s_i s_j ,$$

which decreases under asynchronous updates of single units ([[Asynchronous sign updates]]); a stored pattern is a fixed point of the update ([[demircigil2017model]], Section 1: stable under the retrieval dynamics), and presenting a corrupted pattern to the network lets the dynamics descend the energy toward a stored one.

In its **modern continuous form** ([[ramsauer2020hopfield]]), the states are continuous vectors $\xi \in \mathbb{R}^d$ (their norm stays finite by the quadratic term of the energy), the stored patterns $x_1, \dots, x_N$ are continuous vectors in $\mathbb{R}^d$, taken on a sphere of radius $r\sqrt{d-1}$ in the capacity theorem, and the energy is

$$E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2} \xi^\top \xi ,$$

with $X = (x_1, \dots, x_N)$, $\mathrm{lse}$ the log-sum-exp at inverse temperature $\beta$, and the state updated by the modern Hopfield update ([[Modern Hopfield update]]),

$$\xi^{\text{new}} = X\, \mathrm{softmax}(\beta X^\top \xi) .$$

This update is the attention mechanism of the transformer ([[The update rule of a modern Hopfield network is the attention mechanism of the transformer]]).

> [!notation]
> - $N$ — the number of units of a Hopfield network.
> - $M$ — the number of stored patterns of a classical Hopfield network, and, in the modern form, the largest pattern norm $M = \max_i \lVert x_i \rVert$.
> - $\mu$ — an index over the stored patterns.
> - $s_i$ — the state of unit $i$ of a network with binary states: $+1$ or $-1$.
> - $J_{ij}$ — the weight between units $i$ and $j$ of a classical Hopfield network: the outer product of the stored patterns, $J_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$. The source writes `T_{ij}`, and the $1/N$ normalization is a matter of convention: [[demircigil2017model]] writes the same weight with no $1/N$.
> - $\xi$ — a vector of the associative space: in the modern form, the state of the network (the query pattern presented to it), a continuous vector in $\mathbb{R}^d$; in the classical form, $\xi^\mu$ is stored pattern $\mu$, a binary vector in $\{-1, +1\}^N$ with $\xi^\mu_i$ its $i$th component.
> - $E$ — the energy of a network: the function that the dynamics of the states decreases. In the modern form, $E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2}\xi^\top \xi$.
> - $\mathrm{lse}$ — the log-sum-exp of a vector of scores at inverse temperature $\beta$: $\mathrm{lse}(\beta, x) = \beta^{-1} \log \sum_i \exp(\beta x_i)$.
> - $\beta$ — the inverse temperature of a modern Hopfield network: the scale of the scores in the softmax of the update, and the sharpness of the interaction between patterns.
> - $\mathrm{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $T$ — the retrieval dynamics of a classical Hopfield network: the map that updates the states; a pattern is stored if it is a fixed point of $T$ ([[demircigil2017model]], Section 1).

```quote
The standard model of associative memory [1] uses a system of $N$ binary neurons, with values $\pm 1$. A configuration of all the neurons is denoted by a vector $\sigma_{i}$. The model stores $K$ memories, denoted by $\xi^{\mu}_{i}$, which for the moment are also assumed to be binary. The model is defined by an energy function, which is given by [...] $E=-\frac{1}{2}\sum\limits_{i,j=1}^{N}\sigma_{i}T_{ij}\sigma_{j},\ \ \ \ T_{ij}=\sum\limits_{\mu=1}^{K}\xi^{\mu}_{i}\xi^{\mu}_{j},$ [...] and a dynamical update rule that decreases the energy at every update. The basic problem is the following: when presented with a new pattern the network should respond with a stored memory which most closely resembles the input.
```

## Remarks

- The classical form is the standard model of associative memory; [[krotov2016dense]] write it with the energy $E = -\frac{1}{2}\sum_{i,j} \sigma_i T_{ij} \sigma_j$ and the outer-product weights $T_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$, and call $n=2$ the case of the standard model. This wiki writes the weights $J_{ij}$ and the states $s_i$, because `T` names the dynamics and `w` a weight vector throughout the wiki, and the source of this note writes the weights without the $1/N$ factor.
- The modern form is the continuous-state network of [[ramsauer2020hopfield]], which the paper presents as a modification of the energy of the modern Hopfield networks of [[demircigil2017model]], whose interaction function is exponential rather than polynomial.
- [[demircigil2017model]] describe the same classical model with the synaptic efficacy $J_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$ and a dynamics $T$ under which a pattern is stored if it is stable, $T_i(\xi^\mu) = \xi^\mu_i$ for all $i$; this is the same outer-product weight and the same retrieval idea as the definition above.
- A modern Hopfield network with one update of the whole state, as in the definition above, is a layer that a deep network activates once; a network of [[krotov2016dense]] may be updated many times, one unit at a time, by [[Asynchronous sign updates]].
- The classical network has a spin-glass reading: with random patterns, over-storing makes neighbouring memories merge into a ground state that has nothing to do with any stored memory ([[krotov2016dense]], Section 2), and [[demircigil2017model]] report the rigorous capacity figures of the classical model, from [13] and [3] of its references, and prove them for the generalized model.