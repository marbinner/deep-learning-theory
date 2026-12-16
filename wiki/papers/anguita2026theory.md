---
type: paper
title: "A Theory of How Pretraining Shapes Inductive Bias in Fine-Tuning"
authors: [Nicolas Anguita, Francesco Locatello, Andrew M. Saxe, Marco Mondelli, Flavia Mancini, Samuel Lippl, Clémentine Dominé]
year: 2026
venue: "Forty-third International Conference on Machine Learning (ICML 2026)"
arxiv: "2602.20062"
summary: Derives the implicit bias and generalization error of pretraining followed by fine-tuning in diagonal linear networks as a function of the initialization scales and the pretrained predictor.
review: draft
---

## What it shows

- For a diagonal linear network trained by gradient flow on a pretraining task and then fine-tuned from a rebalanced zero-output initialization, the gradient-flow solution is the minimizer over the interpolants of a separable penalty whose coordinate scales depend on the pretrained predictor, the absolute and relative initialization scales, and the readout reinitialization scale (Theorem 4.1, Section 4.1).
- Under the replica assumption, the high-dimensional generalization error is obtained by decoupling the implicit optimization problem into scalar denoising problems solved by fixed-point equations (Proposition 4.2, Section 4.2).
- Two measures of the penalty, the order with respect to the downstream coefficient and the pretraining dependence with respect to the pretrained coefficient, satisfy a trade-off across the whole initialization spectrum: the order lies in the interval from one to two, the pretraining dependence lies in the interval from minus one to zero, and their sum lies in the interval from one to two (Proposition 5.1, Section 5.1).
- Four learning regimes follow from the trade-off: rich and pretraining-independent, lazy and pretraining-dependent, lazy and pretraining-independent, and an intermediate rich and pretraining-dependent regime (Sections 5.1 and 5.2).
- Experiments with ResNet-18 on CIFAR-100 vary the absolute scale, relative layer scale and readout reinitialization scale; follow-up ResNet experiments on SVHN, with Adam and a different class split vary the relative scale, and Transformer experiments on modular arithmetic vary balancedness by scaling the embedding. The paper reports that smaller scales generally improve fine-tuning in the direction the theory predicts (Section 6 and Appendix D).

## Limits

- The theorems are for two-layer diagonal linear networks trained by gradient flow on mean-squared error, with the network rebalanced after pretraining so that its predictor is zero at the start of fine-tuning.
- The generalization-error formula uses the non-rigorous replica method (Section 4.2).
- The paper states that the experiments on ResNets and transformers do not explicitly control sparsity levels or feature overlap, that its analysis does not cover their nonlinearities, residual connections or batch normalization, and that a more careful study is left open (Section 6 and Section 7).
