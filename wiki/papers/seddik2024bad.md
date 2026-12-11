---
type: paper
title: "How Bad is Training on Synthetic Data? A Statistical Analysis of Language Model Collapse"
authors: ["Mohamed El Amine Seddik", "Suei-Wen Chen", "Soufiane Hayou", "Pierre Youssef", "Merouane Debbah"]
year: 2024
arxiv: "2404.05090"
summary: "Models recursive training of a language model on its own outputs as a random walk on the probability simplex, and proves that training only on synthetic data collapses to a point mass while mixing in real data keeps the model near truth."
review: draft
---

## What it shows

- Models the output distribution of a language model trained on $n$ synthetic samples from the previous generation as a random walk on the probability simplex over the vocabulary, whose absorbing states are the point masses (Section 2.2).
- Theorem 1: in the fully synthetic setting the expected sum of squared probabilities grows to $1$ exponentially in the number of generations, the probability of total collapse grows exponentially, and the expected time to total collapse is between $n$ and $n^2$ (Section 3.1).
- Proposition 1: the limiting distribution is the point mass on the token with the highest initial probability, which formalizes the early and late collapse of Shumailov et al. (2023) in this model.
- Theorem 2: with real data mixed in at every generation the sum of squared probabilities stays close to its initial value when the number of real samples is large compared with the synthetic ones (Section 3.2).
- Theorem 3: the expected $\ell_1$ deviation of the $m$-th generation's distribution from the first is bounded independently of $m$ by a term that is small when the number of synthetic samples is logarithmic in the vocabulary size, so the synthetic samples must be exponentially fewer than the real ones to keep the distribution close.
- Verifies the results with a GPT-2 style character-level model on tiny Shakespeare (Section 4.1).

## Limits

- The model treats the language model as a distribution over tokens conditioned on a context, with no functional approximation error; the paper says it reduces the effect of functional approximation error by using the same architecture and training parameters at every generation (Section 4.1).
- The experiments are a small character-level model; the bounds are for the statistical model, not for a trained network.