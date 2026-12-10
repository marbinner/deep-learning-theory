---
type: paper
title: "Understanding self-supervised learning dynamics without contrastive pairs"
authors: ["Yuandong Tian", "Xinlei Chen", "Surya Ganguli"]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning, PMLR 139:10268-10278"
arxiv: "2102.06810"
summary: "In a bias-free linear model of BYOL and SimSiam, a stop-gradient and a predictor keep the online weights from decaying to zero; weight decay balances the predictor and the online network."
review: draft
---

## What it shows

- A bias-free linear model of non-contrastive self-supervised learning, with an online network, a predictor and a target network that is either a copy of the online network (SimSiam) or its exponential moving average (BYOL), has a gradient flow whose updates are written in closed form (Lemma 1).
- With the target tied to the online network, removing the stop-gradient makes the weights decay to zero: the vectorized weight matrix follows a linear flow with a positive semi-definite matrix, so it tends to zero whenever the smallest eigenvalue of that matrix stays above a positive constant (Theorem 2).
- Without a predictor, in the same setting, the weights decay to zero whether or not the stop-gradient is used, because the update reduces to a linear decay with a positive-definite matrix (the remark after Theorem 2, Appendix A).
- Weight decay balances the predictor and the online network: the update rules possess an invariance that ties the outer product of the online weights to that of the predictor, with a term that decays at twice the weight decay rate, independently of the dynamics of the target network (Theorem 1).
- Under proportional EMA, isotropic data and augmentation, a symmetric predictor, and a bound on the smallest eigenvalue of the matrix that governs the commutator of the predictor and its input correlation, the eigenspace of the predictor aligns with that of the correlation matrix of its inputs (Theorem 3), and the resulting decoupled dynamics has a collapsed fixed point and a non-collapsed one, whose basins are separated by a threshold that weight decay, the relative predictor learning rate and EMA move (Section 3.2).
- Experiments on STL-10, CIFAR-10 and ImageNet test the predictions of the theory, and the method it motivates, DirectPred, sets the linear predictor to a function of the estimated correlation matrix of its inputs instead of training it, and matches a two-layer nonlinear predictor on ImageNet at 300 epochs (Section 4, Table 9).

## Limits

- The analysis is of a bias-free linear model trained by gradient flow in the limit of large batches and small learning rates; nothing is proved for a nonlinear network, and the theory is compared with experiments rather than extended to them.
- Most of the closed-form dynamics needs the three simplifying assumptions of Section 3: the target proportional to the online network, isotropic data and augmentation, and a symmetric predictor. The paper says these are simplifications whose predictions still hold qualitatively in its experiments.
- The predictor in the theory is linear; the two-layer predictor with BatchNorm and ReLU used in practice is discussed only as an intuition, not analysed.
- The account of the predictor in Appendix D.3 is a fixed-point and stability argument under a model of the augmentation (multiplicative or additive scrambling); it is not a theorem about trained networks.
