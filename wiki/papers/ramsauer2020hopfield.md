---
type: paper
title: "Hopfield Networks is All You Need"
authors: [Hubert Ramsauer, Bernhard Schäfl, Johannes Lehner, Philipp Seidl, Michael Widrich, Thomas Adler, Lukas Gruber, Markus Holzleitner, Milena Pavlović, Geir Kjetil Sandve, Victor Greiff, David Kreil, Michael Kopp, Günter Klambauer, Johannes Brandstetter, Sepp Hochreiter]
year: 2020
venue: "Conference on Learning Representations (ICLR) 2021"
arxiv: "2008.02217"
summary: "Introduces a modern Hopfield network with continuous states whose update rule is equivalent to the attention mechanism of transformers, stores exponentially many patterns, and adds Hopfield layers to deep learning."
review: draft
---

## What it shows

- Defines a continuous-state modern Hopfield network with the energy function $E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2}\xi^\top \xi$ (plus the constant terms $\beta^{-1}\log N + \frac{1}{2}M^2$) and its update rule, which the paper proves converges globally in energy, with all limit points stationary points (Theorems 1–2), where $\mathrm{lse}$ is the log-sum-exp, $X = (x_1, \dots, x_N)$ collects the stored patterns as columns and $M$ is the largest pattern norm.
- Shows the update rule is exactly the attention mechanism of transformers, which lets the paper characterize the heads of BERT-style transformer models.
- Proves a storage-capacity theorem: for random patterns on a sphere of radius $K\sqrt{d-1}$, with probability $1-p$ each pattern is separated enough (more than $\frac{2}{\beta N} + \frac{1}{\beta}\log(2N(N-1)\beta M^2)$) to be a stable fixed point with its own basin, and the number of patterns is at least $\sqrt{p}\,c^{(d-1)/4}$, exponential in $d$ (Theorem 3, where $c$ is the constant of the bound). For a state that starts close to a well separated pattern, the one-update retrieval error is at most $2\mathrm{e}(N-1)M\exp(-\beta\Delta_i)$, exponentially small in the separation $\Delta_i$ (Theorems 4 and 5).
- Integrates the network into deep learning as a layer, and demonstrates it as a pooling, memory and association mechanism on benchmark tasks.

The stored patterns $x_1, \dots, x_N$ and their matrix $X$ are written with the wiki's symbols for inputs and the input matrix, because each stored pattern is an input that the network reads; the dimension $d$ of the associative space is the wiki's input dimension. The state $\xi$ is the query that is presented to the network.

## Limits

- The convergence theorem covers the continuous-state network; the retrieval error and capacity results hold under the pattern-separation conditions above, and the paper states the trade-off that small separation gives high capacity but slow convergence and high error.
- The equivalence with attention is for the specific energy and update rule; the paper does not claim every attention variant has this reading.
- The experiments are on multiple-instance-learning and UCI tasks and on analyses of BERT-style models, not on large language models at scale.

> [!notation]
> - $N$ — the number of neurons of a network, and, in a modern Hopfield network, the number of stored patterns.
> - $M$ — the largest pattern norm of a modern Hopfield network, $M = \max_i \lVert x_i \rVert$: the scale of the stored patterns, and the radius of the sphere they are drawn on in the capacity theorem.
> - $E$ — the energy of a network: the function that the dynamics of the states decreases.
> - $\beta$ — the inverse temperature of a modern Hopfield network: the scale of the scores in the softmax of the update, and the sharpness of the interaction between patterns.
> - $c$ — the constant of the storage-capacity bound of Theorem 3: the number of patterns is at least $\sqrt{p}\,c^{(d-1)/4}$, where $c$ is fixed by $\beta$, $K$ and $p$ through the expression in the theorem.
> - $\Delta$ — the separation of a stored pattern from the others: its self-inner product minus its largest inner product with another stored pattern.
> - $\xi$ — the state of a modern Hopfield network: a continuous vector in $\mathbb{R}^d$, the query pattern that is presented to the network.
> - $\mathrm{lse}$ — the log-sum-exp of a vector of scores at inverse temperature $\beta$: $\mathrm{lse}(\beta, x) = \beta^{-1} \log \sum_i \exp(\beta x_i)$.