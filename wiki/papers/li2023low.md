---
type: paper
title: "Low Dimensional Trajectory Hypothesis is True: DNNs can be Trained in Tiny Subspaces"
authors: [Tao Li, Lei Tan, Zhehao Huang, Qinghua Tao, Yipeng Liu, Xiaolin Huang]
year: 2022
venue: "IEEE Transactions on Pattern Analysis and Machine Intelligence"
arxiv: "2103.11154"
doi: 10.1109/TPAMI.2022.3178101
summary: Extracts a low-dimensional subspace from sampled training trajectories by principal component analysis and reports that training in tens of those directions matches regular full-parameter training.
review: draft
---

## What it shows

- Proposes Dynamic Linear Dimensionality Reduction (DLDR), which samples parameter vectors along a training trajectory, centers them, and takes the top principal directions of the sampled points as an orthonormal basis of a subspace; training then projects gradients and updates into that fixed subspace (Section 3.2 and Algorithm 1). The motivation is a linearized gradient-flow argument in which the trajectory lies in the span of the low-rank gradient matrix at initialization (Section 3.1).
- On CIFAR-10 with a ResNet8 of 78,330 parameters, a 15-dimensional subspace extracted by DLDR from the first 30 epochs of SGD with momentum gives a test accuracy of 85.18% when training in the subspace from scratch, against 83.84% for full-parameter SGD (Section 3.3, Table 1). The top five principal components hold over 90% of the variance of the sampled trajectory (Figure 2).
- On CIFAR-100, training in a 40-dimensional subspace extracted by DLDR reaches test accuracy comparable to full training for 11 architectures with 0.78M to 28.5M parameters (Section 5.2, Table 2). A quasi-Newton method in a 40-dimensional subspace on CIFAR-10 and CIFAR-100 and a 120-dimensional subspace on ImageNet matches full SGD accuracy at lower wall-clock time, including the sampling stage (Section 5.3, Table 3).
- Training in the extracted low-dimensional subspace is more robust to random label noise than full training on CIFAR-10 in the reported experiments (Section 5.4, Figure 5 and Table 4).

## Limits

- The paper reports empirical training and test accuracy, not a generalization bound or a test-error guarantee; the low-dimensional hypothesis is tested through comparable performance rather than proved for standard networks.
- The title, authors and year in this note's front matter are those of the published TPAMI version (DOI 10.1109/TPAMI.2022.3178101): "Low Dimensional Trajectory Hypothesis is True: DNNs can be Trained in Tiny Subspaces", Tao Li, Lei Tan, Zhehao Huang, Qinghua Tao, Yipeng Liu and Xiaolin Huang, 2022. The arXiv:2103.11154 version has title "Low Dimensional Landscape Hypothesis is True: DNNs can be Trained in Tiny Subspaces", five authors (Tao Li, Lei Tan, Qinghua Tao, Yipeng Liu, Xiaolin Huang) and year 2021; the passages cited in the wiki follow that arXiv version.
- The subspace is extracted from a trajectory sampled during training on the same task and dataset, and the dimension is chosen by the authors (15 for ResNet8, 40 for the CIFAR-100 architectures, 120 for ImageNet); the cost of selecting or describing that subspace is not counted in the reported accuracy or time except for the sampling stage.
- The theoretical motivation assumes an infinite-width linearized model and lazy training, which the paper says are too ideal for practical networks (Section 3.1).
