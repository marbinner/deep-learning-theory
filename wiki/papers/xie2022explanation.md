---
type: paper
title: "An Explanation of In-context Learning as Implicit Bayesian Inference"
authors: [Sang Michael Xie, Aditi Raghunathan, Percy Liang, Tengyu Ma]
year: 2022
venue: "International Conference on Learning Representations (ICLR) 2022"
arxiv: "2111.02080"
summary: Models pretraining as a mixture of latent concepts and proves that in-context learning then behaves as implicit Bayesian inference, with simulations on a synthetic dataset.
review: draft
---

## What it shows

- Introduces a pretraining distribution in which each document is generated from a latent concept, a hidden Markov model drawn from a prior over a family of concepts, and a prompt is a concatenation of examples that share a prompt concept.
- Shows that if a language model fits this pretraining distribution, the prediction after a prompt is the posterior predictive distribution, which marginalizes over concepts; in-context learning is then Bayesian inference over the concept.
- Proves that under a distinguishability condition, the signal from each example about the prompt concept exceeds the error from the mismatch between the prompt distribution and the pretraining distribution, the in-context predictor converges to the optimal predictor as the number of examples grows. When the condition fails, the excess risk decreases with the length of each example.
- Builds the GINC synthetic dataset from a mixture of five HMM concepts with about 10 million tokens, and trains transformers and LSTMs on it. In-context accuracy improves with the number of examples and with example length, as the theory predicts.
- Ablations: pretraining on a single concept gives flat in-context curves; pretraining on random transitions (no latent structure) fails; prompts from concepts outside the pretraining family fail.
- Increasing model size improves in-context accuracy even at the same pretraining loss.

## Limits

The theory assumes the model fits the pretraining distribution exactly, and it analyses the pretraining distribution rather than a trained network. The experiments are on a small synthetic dataset. The paper states that what it implies for real pretraining data and for large language models is open.
