---
type: paper
title: "Progress measures for grokking via mechanistic interpretability"
authors: [Neel Nanda, Lawrence Chan, Tom Lieberum, Jess Smith, Jacob Steinhardt]
year: 2023
venue: arXiv preprint
arxiv: "2301.05217"
summary: Reverse engineers the algorithm a one-layer transformer learns on modular addition, and uses it to split grokking into memorisation, circuit formation and cleanup.
review: draft
---

## What it shows

- Trains one-layer ReLU transformers on addition modulo a prime, with 30% of the input pairs, and reverse engineers the network that has generalized.
- Reports [[Fourier multiplication algorithm for modular addition]]: the network represents numbers as sines and cosines at a few key frequencies and adds them with trigonometric identities.
- Defines restricted and excluded loss to track the formation of that algorithm, and reports [[Grokking proceeds through memorisation, circuit formation and cleanup]]: the generalizing circuit is formed before test accuracy rises, and the rise coincides with the removal of the memorising components.
- Reports that grokking in this setting needs weight decay or another regularizer and a limited amount of data: [[Regularisation and limited data for grokking in one-layer transformers]].
- Repeats the analysis for other random seeds, other primes and one- and two-layer transformers, and finds the Fourier algorithm in every model that generalizes with weight decay.

## Limits

The mechanistic analysis is specific to small transformers on modular arithmetic, and the authors say that finding the progress measures took substantial manual work and that they lack a general way to predict when the transition happens. The claim that the circuit generalizes is supported by ablations and approximations, not by a proof.
