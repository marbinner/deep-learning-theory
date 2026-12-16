---
type: paper
title: "How Mask Matters: Towards Theoretical Understandings of Masked Autoencoders"
authors:
  - "Qi Zhang"
  - "Yifei Wang"
  - "Yisen Wang"
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2210.08344"
doi: "10.52202/068431-1967"
summary: "Shows that the masked autoencoder loss is lower bounded by alignment of mask-induced positive pairs and derives downstream guarantees and mask-ratio trade-offs."
review: draft
---

## What it shows

- Formalizes MAE as an encoder-decoder reconstructing the masked complementary view from the visible one and forms the mask graph between the two view sets (Section 3.1, Eq. (1)–(2)).
- Under the existence of a pseudo-inverse encoder with bounded autoencoding error (Assumption 3.1), proves that the MAE loss bounds from below an asymmetric mask-graph alignment loss (Theorem 3.2), which in turn bounds from below the symmetric alignment loss on the mask-induced augmentation graph (Theorems 3.3 and 3.4).
- Shows that a fully collapsed encoder cannot minimize the MAE loss because of the sample-dependent reconstruction target (Theorem 3.6), yet reports that MAE still suffers dimensional collapse, measured by a decreasing effective rank of features on ImageNet-100 (Section 3.3, Figure 1); proposes U-MAE with an explicit uniformity regularizer (Eq. (10)–(11)), which improves linear probing on CIFAR-10, ImageNet-100 and ImageNet-1K.
- Under Assumption 3.1 and a bi-Lipschitz decoder, bounds the MAE loss by the encoder-space alignment loss (Corollary 3.5) and the U-MAE loss by the spectral contrastive loss (Theorem 3.7), then bounds the downstream classification error of U-MAE by its pretraining loss plus a mask-induced label error (Theorem 4.1) and gives a common lower bound in terms of residual augmentation-graph eigenvalues (Theorem 4.2).
- Argues from Theorems 4.1 and 4.2 and reports measurements on CIFAR-10 that the mask ratio trades a label error that grows with the ratio against augmentation-graph connectivity, with a relative intra-class/inter-class distance sweet spot near a mask ratio of 0.7 (Section 4.2, Figure 2).

## Limits

- The alignment and downstream bounds are about the population losses and the augmentation graph they induce; the finite-sample experiments test linear probing on CIFAR-10, ImageNet-100 and ImageNet-1K with ViT backbones, not the bounds' constants.
- Assumption 3.1 posits a pseudo-inverse encoder with small autoencoding error for each decoder, and the downstream guarantee requires the decoder to be bi-Lipschitz; the paper gives no bound on how close its Lipschitz constant is to one for a trained network.
- The downstream result is an upper bound for the mean classifier built from class-mean features plus a common lower bound on the loss, not a theorem that gradient descent on a real MAE reaches the minimizer.
