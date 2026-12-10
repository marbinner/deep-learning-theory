---
type: paper
title: "Backward Feature Correction: How Deep Learning Performs Deep (Hierarchical) Learning"
authors: [Zeyuan Allen-Zhu, Yuanzhi Li]
year: 2023
venue: "COLT 2023 (PMLR 195)"
arxiv: "2001.04413"
url: "https://proceedings.mlr.press/v195/allen-zhu23a.html"
summary: Shows that a deep quadratic network trained by a variant of SGD learns a hierarchical target of degree growing with its depth in polynomial time, and that kernel methods need super-polynomial many samples for it.
review: draft
---

## What it shows

- For every input dimension $d$, there is a concept class of polynomials whose degree grows with the dimension, given by target networks of $L = o(\log\log d)$ quadratic layers, that a quadratic DenseNet of the same depth learns to any error from polynomially many samples in polynomial time, by a variant of SGD with layerwise pre-training (Theorem 1).
- The mechanism is *backward feature correction*: once the first $\ell$ layers reach a small error, the hidden features of every lower layer are close to the target's features up to a unitary transformation, so training the higher layers also improves the lower ones (Theorem 2).
- No kernel method learns the class from fewer than a constant times $\binom{d}{2^{L-1}}$ samples: for every Mercer kernel and every sample size up to that number, at least $99\%$ of the target functions have population risk of the order of $\alpha_L^2 \log^{-2^{L+2}} d$ (Theorem H.1). Lower bounds of the same order are proved for linear regression over a fixed feature map (Theorem H.3) and for two-layer networks with activations of degree at most $2^L$ on a width-one target (Theorem H.7).
- On WideResNet-34 trained on CIFAR, the paper reports that the features of a network trained on only the first $\ell$ layers differ from those of the fully trained network, and that training all layers together changes those features back towards the fully trained network's, with the correlation of layer weights before and after correction above 0.9 (Section 3.1; Section 8.5, Figures 3, 10, 11 and 12).

## Limits

The theorem is stated for quadratic activations and a DenseNet with skip links, for target networks whose weights are well conditioned, whose widths do not increase with the depth and whose layer coefficients have an information gap; it is not stated for ReLU networks, for a class of targets that is not itself a network, or for data that is not drawn from the isotropic distribution of Section 5. The positive result trains a reparameterized network with added distillation regularizers and a layerwise pre-training schedule, not vanilla SGD on the network as written. The negative result covers kernel methods, fixed feature maps and two-layer networks with at most a super-polynomial number of neurons; the paper says it knows of no other simple algorithm that learns the class in polynomial time.

> [!notation]
> - $\alpha_L$ — the coefficient of the last layer of a target network, which the paper's lower bound is stated in terms of.
