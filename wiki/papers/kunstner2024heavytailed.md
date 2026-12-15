---
type: paper
title: "Heavy-Tailed Class Imbalance and Why Adam Outperforms Gradient Descent on Language Models"
authors: ["Frederik Kunstner", "Robin Yadav", "Alan Milligan", "Mark Schmidt", "Alberto Bietti"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2402.19449"
summary: Identifies heavy-tailed class imbalance as a key factor in Adam's advantage over gradient descent on language models, and proves on a simplified model that sign descent is immune to it.
review: draft
---

## What it shows

- **A performance gap across class frequencies** (Sections 1-2): on language transformers, and reproduced on vision CNNs, vision transformers and linear models, gradient descent makes slow progress on the low-frequency classes of a heavy-tailed label distribution while Adam makes progress on all classes; the gap already appears with full-batch deterministic gradient descent, so it is not caused by the noise of minibatches.
- **Imbalanced, correlated gradients and Hessians** (Section 3.2, Proposition 2): on a linear softmax model, once the model assigns samples to their correct classes, the gradient norm and the Hessian trace of each class block become correlated with the class frequency, the pattern that is hypothesized to favour Adam as a preconditioner; the correlation appears during training and is diagonal-block dominant.
- **A provable separation** (Section 3.3, Theorem 3): on a simplified imbalanced problem with one sample per class direction, in continuous time, the loss of class $k$ decreases at a rate proportional to the inverse of the product of its frequency and time under gradient flow, while sign descent decreases it exponentially fast in time, independently of the class frequency.
- **The direction, not the magnitude** (Section 2.3): among gradient descent, normalized gradient descent, sign descent and Adam, with and without momentum, changing the update direction to the sign is what closes the performance gap across class frequencies; upweighting the losses of low-frequency classes also helps gradient descent, which supports the imbalance hypothesis.

## Limits

- The author order here follows the arXiv record (arXiv:2402.19449 lists Kunstner, Yadav, Milligan, Schmidt, Bietti), which `dlt verify` compares the note against; the published NeurIPS proceedings page (DOI: 10.52202/079017-0948, https://proceedings.neurips.cc/paper_files/paper/2024/hash/350e718ff74062b4bac2c6ffd9e1ac66-Abstract.html) lists the last three differently — Kunstner, Milligan, Yadav, Schmidt, Bietti. A reader of either version sees the order of that version.
- The provable result is for gradient flow and continuous-time sign descent on a stripped-down problem in which every sample of a class is the same basis vector; the paper calls the setting oversimplified, biased towards sign descent, and inadequate for large step sizes.
- The study is of optimization performance; the paper notes that the observations need not carry to validation loss in settings prone to overfitting.
- The experiments are on small transformers, ResNets and ViTs on imbalanced subsets of ImageNet and on synthetic linear models; the claim is about a key factor in the gap on language models, not a complete explanation of it.