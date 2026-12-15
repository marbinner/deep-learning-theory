---
type: paper
title: "REPAIR: REnormalizing Permuted Activations for Interpolation Repair"
authors: [Keller Jordan, Hanie Sedghi, Olga Saukh, Rahim Entezari, Behnam Neyshabur]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2211.08403"
summary: Identifies variance collapse as the reason aligned interpolation of deep networks still has a barrier, and shows that rescaling the preactivations of the interpolated network removes 60-100% of it.
review: draft
---

## What it shows

- Observes that neuron alignment alone is insufficient for low-barrier linear connectivity between SGD solutions in deep networks, because interpolated deep networks suffer variance collapse: the variance of their activations decays with depth, until the last layers are nearly constant (Sections 1, 3, Figure 2).
- Explains the collapse by the statistics of aligned units: two aligned units have correlation about 0.4, so the variance of their midpoint interpolation is about 0.7 of the endpoint variance, and the effect compounds with depth (Section 3.2).
- Proposes REPAIR, which rescales the preactivations of the interpolated network so that the statistics of each channel match the interpolation of the endpoint statistics, in a closed-form approximate variant and a forward-pass exact variant using added BatchNorm layers (Section 4).
- Measures 60-100% relative barrier reduction across architecture families and tasks: 74% for ResNet50 on ImageNet and 90% for ResNet18 on CIFAR-10, with the barrier shrinking below 0.05 for wide BatchNorm and LayerNorm ResNet20s on CIFAR-10 (Sections 5.1-5.3, Figures 4-6).
- Notes that LayerNorm ResNets reach a relatively low barrier before REPAIR, which the paper reads as resolving the apparent contradiction between [[singh2020model]] and [[ainsworth2023git]] on zero-barrier connectivity of wide ResNets (Section 5.1).

## Limits

The paper is empirical: it does not prove that aligned interpolation has a barrier, nor that REPAIR removes it, and the variance-collapse explanation is a statistical calculation that the authors say cannot be rigorously extended to deeper layers. The barriers it reports remain large for the hardest settings (ResNet50 on ImageNet, 20.1% after REPAIR), and the paper suggests larger widths may be needed for difficult datasets. The paper reads its results as support for the conjecture of [[entezari2022role]], with the caveat that REPAIR moves "out of the realm of strictly permuted linear interpolation" (Section 6); the conjecture is about the barrier of the network the permutation produces, and REPAIR changes that network by rescaling, so whether its results bear on the conjecture or on whether permutation alone suffices is a reading the paper does not settle.