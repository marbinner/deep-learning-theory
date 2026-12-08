---
type: paper
title: "What's Hidden in a Randomly Weighted Neural Network?"
authors: [Vivek Ramanujan, Mitchell Wortsman, Aniruddha Kembhavi, Ali Farhadi, Mohammad Rastegari]
year: 2020
venue: Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR) 2020, pp. 11890–11899
arxiv: "1911.13299"
summary: Proposes edge-popup, which finds subnetworks of randomly weighted networks that reach competitive accuracy without changing any weight, including on ImageNet.
review: draft
---

## What it shows

- States a complementary conjecture to the lottery ticket hypothesis: a sufficiently overparameterized network with random weights contains a subnetwork that achieves competitive accuracy without training.
- Introduces edge-popup, which assigns a score to every edge, keeps the top `k` percent of edges in the forward pass, and updates the scores by a straight-through gradient estimator while the weights stay at their random initialization.
- On CIFAR-10, reports that as randomly weighted networks grow wider and deeper, the subnetworks found by edge-popup approach the accuracy of the same architecture trained normally.
- On ImageNet, reports that a subnetwork of a randomly weighted Wide ResNet-50 with signed Kaiming constant weights and 30% of the weights matches the accuracy of a trained ResNet-34, and that a subnetwork of a randomly weighted ResNet-101 with signed Kaiming constant weights reaches 72.3% top-1 accuracy.

## Limits

The result is empirical. The weights are never trained, so this is an existence and search result for untrained subnetworks, not a proof that a sparse subnetwork can be trained in isolation. The paper reports that the distribution of the random weights matters, and that on ImageNet the subnetworks do not match the full trained model.
