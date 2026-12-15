---
type: paper
title: "Coherent Gradients: An Approach to Understanding Generalization in Gradient Descent-based Optimization"
authors: [Satrajit Chatterjee]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "2002.10657"
summary: Proposes that similar examples' gradients reinforce each other so gradient descent fits common patterns before individual examples, and tests this with label-noise and winsorized-gradient experiments on MNIST.
review: draft
---

## What it shows

- States the coherent gradients hypothesis: gradients are coherent, so the summed gradient is stronger in directions where many examples' gradients reinforce each other, and parameter updates are biased towards changes that simultaneously benefit many examples (Section 1).
- Argues heuristically that when per-example gradients have equal norm, the squared norm of the summed gradient is about $m$ times the individual squared norm if they are pairwise orthogonal and about $m^{2}$ times if they are identical, so greater agreement in per-example gradients makes the loss fall faster (Section 2.2, Equations (1) and (2)).
- Reports that on MNIST, as the fraction of randomly permuted training labels rises from 0% to 100%, training takes longer to reach a given accuracy, and pristine examples are learned faster than corrupt ones (Section 2.3, Figure 1).
- Introduces winsorized SGD, which clips the most extreme per-example gradients for each parameter, and reports that larger winsorization reduces overfitting on noisy MNIST while also lowering training accuracy (Sections 3.1 and 3.3, Figure 4).

## Limits

The paper supports its hypothesis with a heuristic argument, thought experiments and perturbative experiments on MNIST with fully connected networks; it does not prove a theorem about gradient descent on a general network. The experiments use fixed architectures, optimizers and label-noise fractions stated in Sections 2.1 and 3.1, and the paper states that a direct verification of the hypothesis is challenging because the similarity between examples changes during training.
