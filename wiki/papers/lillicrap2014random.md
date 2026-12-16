---
type: paper
title: "Random synaptic feedback weights support error backpropagation for deep learning"
authors: [Timothy P. Lillicrap, Daniel Cownden, Douglas B. Tweed, Colin J. Akerman]
year: 2016
venue: "Nature Communications 7, 13276 (2016); arXiv:1411.0247"
arxiv: "1411.0247"
doi: 10.1038/ncomms13276
summary: Introduces feedback alignment, which sends the error through fixed random feedback weights instead of the transpose of the forward weights, and proves convergence for a linear network.
review: draft
---

## What it shows

- Proposes feedback alignment: the output weights are updated as in backpropagation, while the hidden units receive an error signal passed through a fixed random feedback matrix instead of the transpose of the forward weights (Main text, Eq. (2); see [[Feedback alignment]]).
- Reports that on MNIST a three-layer network trained with feedback alignment reaches a lower mean test error ($2.1\%$) than backpropagation ($2.4\%$, $n=20$ runs), and that it also trains deeper non-linear networks and works after half of the weights are removed (Section 2 and Figure 2).
- Proves in Supplementary Proof #1, Theorem 1 that for a one-hidden-layer linear network whose target is a linear map, under standard normal inputs, a full-column-rank feedback matrix and a condition met for all feedback matrices when the forward weights start at zero, the continuous-time feedback-alignment dynamics drive the error matrix to zero.
- Connects the learned forward weights to the feedback weights: the proof uses a conserved matrix relation between the forward and feedback weights, and the paper reports that feedback alignment learns to align its hidden updates with the backpropagated direction.

## Limits

The analytic guarantee is restricted to a one-hidden-layer linear network, standard normal inputs, a particular feedback condition and the zero-initialization condition; the paper says it cannot sharply delimit the class of learning problems where feedback alignment is guaranteed to work (Supplementary Proof #1). The experiments are on small networks and small image tasks, and the proof gives convergence of the error but no rate.
