---
type: paper
title: "Dense Associative Memory for Pattern Recognition"
authors: [Dmitry Krotov, John J. Hopfield]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (2016), 1172-1180"
arxiv: "1606.01164"
summary: Introduces dense associative memory, a family of Hopfield networks with higher-order interactions whose storage capacity grows as a power of the number of neurons, and its duality with a one-hidden-layer network.
review: draft
---

## What it shows

- States the standard binary Hopfield model: $d$ neurons with values $\pm 1$, $P$ stored memories, the Hebbian weight matrix $T = \sum_\mu \xi_\mu \xi_\mu^\top$, and an asynchronous update that lowers the energy at every step. It reports that for random memories the classical capacity is about $0.14\,d$.
- Generalizes the energy to $E = -\sum_{\mu=1}^{P} F\bigl(\xi_\mu^\top s\bigr)$ with an interaction function $F$, and studies the polynomial $F(u) = u^r$ together with its rectified version. The case $r = 2$ is the standard model, and larger $r$ makes each term sharper so that more memories fit before cross-talk intervenes.
- Derives, from a Gaussian approximation of the energy gap of a single spin, the capacity of the order of $d^{r-1}$ for a tolerated error probability, and of $d^{r-1}/\log d$ for perfect recovery. For $r = 2$ this gives $0.14\,d$; for higher $r$ the capacity grows faster than the number of neurons.
- Shows a duality: the one-step update of the dense memory is, in the limit where the classification units start at zero, a feedforward network with one hidden layer whose activation is the derivative of the energy function, with the visible part of each memory as the incoming weights and its label part as the outgoing weights.
- Uses the family on XOR and on MNIST, with $784$ visible units and $2000$ memories, and reports that a cubic rectified polynomial classifies slightly better than the ReLU case $r=2$, that higher powers train faster, and that memories move from feature-like to prototype-like as $r$ grows.

> [!notation]
> - $T$ — the weight matrix of the standard model: the sum of the outer products of the stored memories.
> - $\xi_\mu$ — a stored memory pattern.
> - $\mu$ — an index over the stored memories.
> - $s$ — the state of the network: the vector of the values of its units.
> - $P$ — the number of stored memory patterns.
> - $E$ — the energy of a configuration.
> - $F$ — the interaction function of the generalized energy.
> - $u$ — the scalar argument of the interaction function.
> - $r$ — the interaction power, written `n` in the source.
> - $\alpha_r$ — the numerical constant of the capacity count, fixed by the tolerated error probability.

## Limits

The capacity calculation is a mean-and-variance estimate of the stability of a single memory under a Gaussian approximation of the cross-talk, not a rigorous theorem, and its constant depends on the arbitrary tolerated error threshold. The MNIST experiments compare a small set of hyperparameters chosen on a validation split, without the regularizers the authors list as left out, and the claim of a feature-to-prototype transition rests on inspecting learned memories and their voting statistics.
