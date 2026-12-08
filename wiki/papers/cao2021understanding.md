---
type: paper
title: "Towards Understanding the Spectral Bias of Deep Learning"
authors: [Yuan Cao, Zhiying Fang, Yue Wu, Ding-Xuan Zhou, Quanquan Gu]
year: 2021
venue: "Proceedings of the Thirtieth International Joint Conference on Artificial Intelligence (IJCAI 2021), 2205-2211"
arxiv: "1912.01198"
doi: 10.24963/ijcai.2021/304
summary: Proves that in the neural tangent kernel regime gradient descent learns each eigenfunction at a rate set by its eigenvalue, and computes the eigenvalue order for two-layer ReLU networks on the unit sphere.
review: draft
---

## What it shows

- For an overparameterized two-layer ReLU network trained by gradient descent on the squared loss, bounds the residual projected onto the first neural tangent kernel eigenfunctions by a factor that decays at a rate set by the corresponding eigenvalue, plus an error. The bound holds for arbitrary labels.
- Computes a Mercer decomposition of the neural tangent kernel when the inputs are uniform on the unit sphere: the eigenfunctions are spherical harmonics, the odd degrees above one have eigenvalue zero, and the source's lower bounds for the even degrees decrease with the degree.
- Combines the two results: lower-degree spherical harmonics are learned faster, with fewer samples and narrower networks.
- Confirms the order in experiments with a two-layer network of 4,096 hidden units on 1,000 samples from combinations of spherical harmonics, and finds that it persists for non-uniform input distributions.

## Limits

The theorems are stated in the neural tangent kernel or lazy-training regime, with width, sample size, initialization and step size conditions. The paper says a characterization beyond that regime is future work. The non-uniform experiments treat the mismatch as model misspecification; they are experiments, not a theorem.