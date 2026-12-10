---
type: paper
title: "Large Associative Memory Problem in Neurobiology and Machine Learning"
authors: [Dmitry Krotov, John J. Hopfield]
year: 2020
venue: "Conference on Learning Representations (ICLR) 2021"
arxiv: "2008.06996"
summary: 'Reviews dense associative memories and their effective theories: the dense limit, the modern Hopfield limit with a softmax activation and a log-sum-exp energy, and the spherical memory.'
review: draft
---

## What it shows

- Frames the storage of an exponentially large number of memories in feature space as the "large associative memory problem" and studies the effective theories of dense associative memories with a hidden layer of feature neurons.
- Shows that the dense associative memory limit of these models (Model A) gives the energy of Krotov & Hopfield 2016 with a polynomial of the overlaps, and that the modern Hopfield network limit (Model B), with a log-sum-exp hidden layer and a quadratic visible layer, gives in its zero-temperature limit the log-sum-exp energy $E = \frac{1}{2}\sum_i v_i^2 - \log\sum_\mu \exp\bigl(\sum_i \xi_{\mu i} v_i\bigr)$ studied by Ramsauer et al. 2020, up to additive constants.
- Shows that in the Model B limit the hidden-layer activation is the softmax, so the retrieval dynamics of the modern Hopfield network is an attention mechanism, and relates the models to the classical Hopfield network in the appendix.

## Limits

- The paper is a review and a derivation of the effective theories; the capacity and retrieval theorems are those of the papers it reviews, not new results.
- The biological reading of the models as hypotheses about memory in the brain is offered as a possibility, not as evidence.

> [!notation]
> - $E$ — the energy of a network: the function that the dynamics of the states decreases.
> - $v_i$ — the state of visible unit $i$ of a dense associative memory: a continuous variable whose energy the memory minimizes.
> - $\xi_{\mu i}$ — the $i$th component of stored pattern $\mu$ of a dense associative memory: the value of the pattern at visible unit $i$.
> - $\mu$ — an index over the stored patterns of a dense associative memory.