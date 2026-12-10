---
type: paper
title: "Exploring the Vulnerability of Deep Neural Networks: A Study of Parameter Corruption"
authors: [Xu Sun, Zhiyuan Zhang, Xuancheng Ren, Ruixuan Luo, Liangyou Li]
year: 2020
venue: "AAAI Conference on Artificial Intelligence (AAAI), 2021"
arxiv: "2006.05620"
doi: 10.48550/arXiv.2006.05620
summary: Proposes an indicator of parameter vulnerability — the maximum loss change under a norm-bounded corruption of the parameters — and training that corrupts the parameters to find ones more resistant to corruption and more accurate.
review: draft
---

## What it shows

- The vulnerability of the parameters of a neural network is measured by an indicator: the maximum change of the loss when the parameters are corrupted by a vector of norm $\varepsilon$ with at most $n$ non-zero entries (Definitions 1 and 2).

> [!notation]
> - $\varepsilon$ — the size of the corruption: the bound the corruption constraint puts on the norm of the perturbation added to the parameters.
- A gradient-based corruption, which takes the corruption to be the maximizer of the first-order estimate of the loss change, approximates the indicator to the same order infinitesimally as the perturbation shrinks, and exposes more damage than random corruption at the same perturbation length (Theorem 2, Section 4.2).
- Probing the vulnerability of the components of ResNet-34 and Transformer shows that the normalization layers are the most prone to parameter corruption, convolution layers are more sensitive than fully connected ones, and embedding and attention layers are relatively robust (Section 4.3).
- Adding the corruption to training — the adversarial corruption-resistant loss, which is the loss at the corrupted parameters plus a penalty on the gradient norm — improves test accuracy on image classification, machine translation, language modelling and dependency parsing against the baseline, and the parameters found by it are more resistant to corruption (Section 5, Table 2).

## Limits

- The indicator is defined on a corruption constraint that bounds the number of corrupted entries; the theorems are stated for that constraint and for a loss that is convex and smooth in a neighbourhood of the parameters.
- The claim that corruption resistance implies better generalization is an empirical observation of the paper — "parameters that are resistant to corruption, may entail better generalization" — not a theorem.
- The accuracy improvement of the adversarial corruption-resistant training is measured on the tasks and architectures studied; the paper reports that too large a corruption magnitude harms learning, and the best configuration has to be found.