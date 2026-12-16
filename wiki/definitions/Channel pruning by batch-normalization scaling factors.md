---
type: definition
kind: procedure
axis: algorithm
summary: "Pruning whole channels to a target ratio by keeping the channels whose batch-normalization scaling factors are largest and retraining the remainder."
source: "[[you2020drawing]]"
locator: "Section 3.1 and Section 3.3"
review: draft
---

**Channel pruning by batch-normalization scaling factors** is a structured pruning procedure. A convolutional network is trained, and the learned scaling factors of its [[Batch normalization|batch normalization]] layers are read as scores for their channels. A binary ticket mask is formed by keeping the channels whose scaling factors are largest and pruning the rest to a target fraction of channels. The pruned network is then retrained with the mask fixed, starting from the weights at the training step at which the mask was drawn in the early-bird experiments of the source.

```quote
We follow the main idea of (Frankle & Carbin, 2019), but instead prune networks trained at much earlier points (before the accuracies reach their final top values), to see if reliable tickets can still be drawn. [...] We adopt the same channel pruning in (Liu et al., 2017) for all experiments since it is hardware friendly and aligns with our end goal of efficient training (Wen et al., 2016). [...] We follow (Liu et al., 2017) to consider the scaling factor $r$ in batch normalization (BN) layers as indicators of the corresponding channels’ significance. Given a target pruning ratio $p$, we then prune the channels with top $p$-percentage smallest $r$ values. Denote the pruned channels as 0 while the kept ones as 1, the original network can be mapped into a binary “ticket mask”.
```

## Remarks

- The source follows the channel pruning of Liu et al. (2017) and writes the scaling factors as `r` and the target pruning ratio as `p`; the wiki uses $\gamma_j$ for the batch-normalization scaling factor and $p$ for the number of parameters, so the ratio is left in words here.
- The procedure fixes the way the mask is drawn, not the optimizer or loss used to train the network; in the source these are stochastic gradient descent with momentum 0.9 and weight decay $10^{-4}$ for the CIFAR experiments (Section 3.1).
