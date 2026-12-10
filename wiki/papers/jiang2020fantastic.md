---
type: paper
title: "Fantastic Generalization Measures and Where to Find Them"
authors: [Yiding Jiang, Behnam Neyshabur, Hossein Mobahi, Dilip Krishnan, Samy Bengio]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1912.02178"
summary: Trains more than 10,000 convolutional networks on CIFAR-10 and SVHN, computes over 40 complexity measures on each, and reports which families rank the generalization gap consistently under seven varied hyperparameters.
review: draft
---

## What it shows

- Reports the first large-scale study of generalization measures: 2,187 models from a grid of seven hyperparameters with three values each, on CIFAR-10, repeated five times and once more on SVHN for more than 10,000 trained convolutional networks, each with more than 40 complexity measures computed on it. See [[Training stops at a fixed cross-entropy]] and [[Trained by momentum SGD, Adam or RMSProp]] for the setting.
- Proposes to measure how well a measure tracks the generalization gap with Kendall's rank correlation, and a granulated coefficient that averages the correlation within each hyperparameter axis, so that a measure that predicts only one hyperparameter rates lower than one that predicts all of them. See [[The spectral norm bound anti-correlates with the generalization gap]].
- Reports that the spectral bound, a product of spectral norms of the layers, is strongly negatively rank-correlated with the generalization gap, overall and within every hyperparameter axis, and that the Frobenius distance from initialization is negatively correlated while the parameter norm is weakly positively correlated. See [[The spectral norm bound anti-correlates with the generalization gap]].
- Reports that the sharpness-based measures it derives are the most predictive of the families it tests: the magnitude-aware worst-case sharpness measure, the inverse of the perturbation scale under which the perturbed training error stays at most $0.1$, has the largest granulated coefficient of all the measures. See [[Sharpness-based generalization measures rank the gap best in a large-scale study]].
- Reports that the variance over training examples of the per-example gradient near the end of training is positively correlated with the gap within every hyperparameter axis. See [[Gradient noise at the end of training predicts the generalization gap]].
- Adds a conditional-independence test over the hyperparameters as a further criterion, and reports that the spectral bound has the largest conditional mutual information of all the measures it compares, most of whose predictive power comes from the network depth.

## Limits

- The models are convolutional networks only, on two image-classification datasets, at the sizes that fit a grid of 2,187 runs; the paper says its architectures are relatively small and do not reflect production models.
- The study measures rank correlation, not causal effect. The paper states that a hyperparameter may cause both a change in the measure and a change in the gap, and that its granulated coefficient and independence test are only a small step towards the causal question.
- Most of the analysis is on CIFAR-10; the SVHN replication is in the appendix, and the paper reports that the models there behave consistently with CIFAR-10 without giving the SVHN numbers in the main text.