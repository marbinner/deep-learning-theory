---
type: paper
title: "Optimal Task Order for Continual Learning of Multiple Tasks"
authors: ["Ziyan Li", "Naoki Hiratani"]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.03350"
summary: Derives the final error of continual learning in a linear teacher-student model with latent factors as a function of the ordered task correlation matrix, and proposes periphery-to-core and max-path ordering rules validated on image tasks.
review: draft
---

## What it shows

- Defines a linear teacher-student model in which several tasks share a latent factor, with each task's inputs and targets generated from that factor by random mixing matrices whose correlations across tasks are given by input and target correlation matrices (Section 3.1, Eqs. (1)–(4)).
- Proves that after the tasks are learned in sequence by gradient descent, in the limit where the latent dimension is much smaller than the input dimension, the average final error is a function of the target correlation matrix and the input correlation matrix with its strictly upper-triangular part; the dependence on the upper triangle makes the final error depend on task order (Theorem 3.1, Eq. (8); see [[Task order changes the final error in a linear teacher-student model through the upper-triangular correlation matrix]]).
- Expands the error to first order in a small perturbation of a constant off-diagonal correlation, obtaining a weighted sum over pairwise task correlations with position-dependent coefficients and a quadratic remainder (Theorem 4.1, Eqs. (11)–(12); see [[To first order the order dependence of the final error is a weighted sum of pairwise task correlations]]).
- Reads the two parts of the coefficient as a periphery-to-core rule, placing less typical tasks earlier, and a max-path rule, making adjacent tasks dissimilar on the task dissimilarity graph (Sections 4.2–4.3).
- Estimates task similarity in image classification from bidirectional zero-shot transfer between separately trained networks (Eq. (16), Section 5.1) and reports that the periphery-to-core order outperforms the core-to-periphery order and the max-path order outperforms the min-path order, both against random orders, on Fashion-MNIST, CIFAR-10 and CIFAR-100 with multilayer perceptrons and convolutional networks (Section 5.2, Figures 5 and 9; see [[Zero-shot transfer task similarity orders image classification tasks by the periphery-to-core and max-path rules]]).

## Limits

- The analytical results assume a linear model with Gaussian correlated latent-factor tasks, each task learned once to convergence, and for the perturbation analysis a constant off-diagonal correlation plus a small perturbation; the source states that the rules are derived under random task generation and that relaxing convergence per task is future work (Section 6, Limitations).
- The image experiments test the periphery-to-core rule against the core-to-periphery order and the max-path rule against the min-path order, both against random orders, not against the optimal permutation or an exhaustive comparison with orders from a higher-order model; they use five binary tasks and 100 randomly drawn task sets.
- The pairwise similarity in the image experiments is an estimate from zero-shot transfer, not the generative correlation matrix of the linear model.
