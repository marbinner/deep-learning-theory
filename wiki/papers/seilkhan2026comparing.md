---
type: paper
title: "Comparing Classical and Quantum Variational Classifiers on the XOR Problem"
authors: [Miras Seilkhan, Adilbek Taizhanov]
year: 2026
arxiv: "2602.24220"
summary: Compares logistic regression, a one-hidden-layer multilayer perceptron and a variational quantum classifier on the XOR problem, and records the proof that no linear classifier separates its four points.
review: draft
---

## What it shows

- Section 2.1, "Why a linear model cannot solve XOR", writes the four input-output pairs of the XOR function and assumes a linear classifier $\hat y(x) = \mathbf{1}[w^\top x + b > 0]$ that classifies all four correctly. The four constraints are inconsistent, so no linear classifier separates the XOR dataset, which the paper says was originally observed by Minsky and Papert (Section 2.1).
- Compares logistic regression, a one-hidden-layer multilayer perceptron and a two-qubit variational quantum classifier of depths one and two on synthetic XOR data with Gaussian noise. Logistic regression and the depth-one circuit fail to represent XOR reliably, while the multilayer perceptron and the depth-two circuit reach perfect test accuracy in the representative settings (Abstract).
- Reports that the multilayer perceptron reaches the same maximal accuracy as the deeper quantum circuit with lower binary cross-entropy and substantially shorter training time, and that the quantum circuit shows no clear empirical advantage in robustness or efficiency in the configurations examined (Abstract).

## Limits

The paper is an empirical comparison of small models on synthetic XOR data, not a theory of the perceptron. The XOR proof is the classical one and the paper attributes it to Minsky and Papert; the paper does not study the perceptron algorithm or its mistake bound, and its linear classifier in the experiments is logistic regression. This note records the abstract and Section 2.1 and does not summarize the experiments.
