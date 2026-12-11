---
type: paper
title: "Training Feedforward Neural Networks with Standard Logistic Activations is Feasible"
authors: [Emanuele Sansone, Francesco G. B. De Natale]
year: 2017
venue: "arXiv preprint"
arxiv: "1710.01013"
summary: Shows that feedforward and recurrent networks with standard logistic activations can be trained with an initialization derived from maximizing the information propagated by one neuron.
review: draft
---

> [!notation]
> - $\mu$ — the mean of the pre-activation of a neuron.

## What it shows

- Derives, from an information-theoretic analysis of a single neuron with the standard logistic activation, the initialization conditions $\mu=0$ and $\sigma=\sqrt{\pi/2}$ on the mean and standard deviation of the pre-activation (Theorem 1).
- Proposes an initialization from those conditions and reports that it trains networks with logistic activations on XOR, MNIST, a copy-memory task and Penn Treebank, reaching test errors comparable to those of networks with hyperbolic tangents on MNIST (Sections VI-A to VI-E).
- Reports that deep networks with logistic activations converge slowly when initialized by earlier schemes and that its initialization makes them converge faster and reach lower test error on MNIST (Tables III and IV).

## Limits

- The conditions are derived for a single neuron whose pre-activation is modelled as Gaussian, and the paper states that they are conditions on the initialization only: enforced during training they would keep every neuron in the linear region of its sigmoid (Section IV).
- The evidence is experimental on four tasks; the paper proves no convergence or generalization guarantee for the networks it trains.
- Only the MNIST experiments compare against networks with hyperbolic tangents; the copy-memory and Penn Treebank experiments compare against an LSTM.