---
type: paper
title: "PEIRA: Why JEPA Self-Distillation May Collapse and How to Prevent It"
authors: ["Michael Arbel", "Basile Terver", "Jean Ponce"]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2605.17671"
summary: "Self-distillation with an optimal linear predictor has a Lyapunov function and converges to canonical directions of the two views, but collapse is stable; an objective is proposed whose only stable points are its minimizers."
review: draft
---

## What it shows

- The setting is an idealized [[Joint-embedding predictive architecture (definition)|joint-embedding predictive architecture]]: two encoders that may be any square-integrable functions, a linear predictor that sits at its ridge regression optimum at every instant, population expectations, continuous time, and a gradient that is stopped at the target view (Sections 3 and 4).
- This flow is in general not the gradient flow of any objective, but it has an explicit Lyapunov function, a polynomial in two second-moment matrices of the embeddings. From every start it converges to an equilibrium that is built from [[Nonlinear canonical correlations of two views|canonical directions]] of the two views (Proposition 4.1). See [[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start]].
- Among the equilibria, the stable ones hold the leading canonical directions with no gaps. The zero representation is one of them, for every strength of the penalty, and so are representations that hold fewer directions than they could (Proposition 4.2). See [[Collapse is a stable equilibrium of self-distillation with an optimal linear predictor]].
- The paper proposes to minimize an objective instead, the [[PEIRA objective]]. Its gradient flow converges from every start too, and its only stable equilibria are its global minimizers (Propositions 4.3 and 4.4). See [[The only stable equilibria of the PEIRA gradient flow are its global minimizers]].
- A stochastic algorithm replaces the population second moments by moving averages over mini-batches. In linear probes, with an embedding of 1024 dimensions, it reaches 69.17% on ImageNet with a ResNet-50 after 100 epochs and 91.68% on CIFAR-10 with a ResNet-18 after 1000 epochs, against 68.81% and 90.92% for VICReg and 66.26% and 92.34% for SIGReg with the same augmentations, optimizer and probe (Section 6, Table 1).
- During training the accuracy of the linear probe rises as the objective falls, on CIFAR-10 and, for each value of the penalty, on ImageNet. The paper suggests the objective as a possible measure of quality that needs no labels (Section 6, Figures 2 and 3).
- On CIFAR-10, self-distillation ends with an effective rank between about 1 and 61 out of 1024 at four initialization scales (Appendix G.12). See [[Self-distillation of a ResNet-18 on CIFAR-10 ends with a low effective rank at four initialization scales]].

## Limits

- The theorems are about the population flow in continuous time with the exact optimal predictor and with no restriction on the encoders. The paper names each step to practice that they leave out: finite step sizes, estimated second moments, moving averages, and neural networks as encoders (Section 7).
- Convergence is as time goes to infinity. No rate and no time is given.
- The target is the online network itself with a stopped gradient. For a target that is a moving average, only the equilibria are covered, because the two dynamics share them. Its convergence and its stability are left open (Section 4.1, footnote 2).
- The canonical correlations are assumed to be distinct. With repeated ones the equilibria keep their form up to a rotation in each group, and that the stability results carry over is a conjecture of the paper (Appendix B.6).
- The objective has a predictor that is computed and not learned, and the self-distillation baseline on CIFAR-10 is the authors' own with a learned predictor. Its training settings differ from those of the proposed method (Appendix G.12). It is not a run of BYOL or of SimSiam as published.
