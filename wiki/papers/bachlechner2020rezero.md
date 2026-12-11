---
type: paper
title: "ReZero is All You Need: Fast Convergence at Large Depth"
authors: [Thomas Bachlechner, Bodhisattwa Prasad Majumder, Huanru Henry Mao, Garrison W. Cottrell, Julian McAuley]
year: 2021
venue: "Proceedings of the Thirty-Seventh Conference on Uncertainty in Artificial Intelligence, PMLR 161:1352-1361"
arxiv: "2003.04887"
summary: Introduces ReZero, a residual connection whose branch is multiplied by one learned scalar initialized to zero, and reports training 10,000-layer networks and 128-layer Transformers without normalization or warm-up.
review: draft
---

## What it shows

- Proposes ReZero (residual with zero initialization): each residual branch is multiplied by one trainable scalar initialized to zero, so that at initialization the network computes the identity and its input-output Jacobian has all singular values equal to one (Section 3, Eq. (4)). The paper argues that this satisfies dynamical isometry at initialization, even where the Jacobian of a single layer has vanishing singular values, as with the rectifier or self-attention (Section 3).
- Works out a toy model of single-neuron layers that all share one weight and one residual weight, where the output is the input times a power of one plus the product of the two, and the input-output Jacobian is that same power (Section 3.1, Eq. (5)). It reports that with the residual weight fixed at one and the shared weight initialized near one, convergence of gradient descent needs a learning rate exponentially small in depth, while with it initialized at zero and learned, convergence needs a learning rate polynomial in depth, assuming a sufficiently well-conditioned cost function (Section 3.1, Eqs. (6)-(8)).
- Reports that ReZero trains fully connected networks of up to 10,000 layers, and that on 32-layer networks trained on CIFAR-10 it reaches the training loss in 7 to 15 times fewer iterations than a plain network, a residual network, or a network with LayerNorm (Section 4, Figure 3).
- Reports that on CIFAR-10 ReZero ResNets reach 80% accuracy in fewer epochs than the same ResNets without it, and reach a lower validation error than gated ResNets, a zero-initialized scale factor, and FixUp at the same hyperparameters (Section 5, Table 2): for ResNet-110 the validation error falls from 6.24% to 5.93% and for Pre-activation ResNet-50 from 5.37% to 4.80%, while for ResNet-56 it rises from 6.27% to 6.58%.
- Reports that a 12-layer ReZero Transformer reaches 1.2 bits per byte on enwiki8 in 8,800 iterations, against 13,690 for the vanilla Transformer with learning-rate warm-up, a speed-up of 56%, and that ReZero with the residual weight initialized to one instead of zero shows no improvement (Section 6.2, Table 3).
- Reports that Transformers of 64 and 128 layers train with ReZero, while the vanilla 64-layer Transformer diverges even with warm-up, and that the 128-layer model reaches 1.08 bits per byte without auxiliary losses (Section 6.3, Table 4).
- Reports that the learned residual weights rise to a peak early in training and then fall to about one over the depth on average, which the paper reads as support for initializing them at zero (Section 6.3, Figure 6).

## Limits

- The argument that ReZero satisfies dynamical isometry is about the initialization, where the residual weight at zero makes the network the identity; Appendix A argues instead that layer normalization and self-attention cannot satisfy dynamical isometry for all input signals, and histograms of the Jacobian's singular values check the claim during training.
- The speed-ups are measured on CIFAR-10 image classification and enwiki8 character language modelling, with the hyperparameters of Appendices B and E; WikiText-2 is used only for the Jacobian singular-value histogram of Figure 5b (Section 6.1).
- The paper says that the deeper Transformer models of Section 6.3 were not tuned (Section 6.3, Appendix C).
- The paper states that a small constant learning rate for the residual weights was important, since otherwise the ReZero model diverges easily (Section 5).
