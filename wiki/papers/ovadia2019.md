---
type: paper
title: "Can you trust your model's uncertainty? Evaluating predictive uncertainty under dataset shift"
authors: [Yaniv Ovadia, Emily Fertig, Jie Ren, Zachary Nado, D. Sculley, Sebastian Nowozin, Joshua Dillon, Balaji Lakshminarayanan, Jasper Snoek]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019), 13991–14002"
arxiv: "1906.02530"
summary: Benchmarks uncertainty methods on image, text and categorical classification under dataset shift, and finds that post-hoc calibration such as temperature scaling fails under shift, where ensembles and dropout do better.
review: draft
---

## What it shows

- **A benchmark of predictive uncertainty under shift** (Sections 1 and 2): the paper compares single models (the vanilla maximum-softmax model), last-layer Bayesian methods (mean-field stochastic variational inference on the last layer, and dropout on the activations before the last layer), deep ensembles, Monte Carlo dropout, stochastic variational inference and temperature scaling on MNIST, CIFAR-10, ImageNet, 20newsgroups and Criteo, on the i.i.d. test set and on increasingly shifted and fully out-of-distribution inputs, with the Brier score, expected calibration error, reliability and entropy as metrics. The Laplace approximation is cited in the related work but is not among the methods the paper runs; it also evaluates a variational Gaussian process as a last layer method in Appendix E, which does not beat the last-layer methods.
- **Post-hoc calibration does not survive shift** (Section 4.1, Figure 1, and Section 4.2, Figure 2): while calibrating on the validation set gives well-calibrated predictions on the i.i.d. test set, it "does not guarantee calibration on shifted data"; nearly all other methods except the vanilla maximum-softmax model beat temperature scaling on the Brier score under shift, and the expected calibration error of temperature scaling grows significantly as the shift grows.
- **Ensembles and dropout do best under shift** (Sections 4.1–4.2, Figures 2 and 3): on CIFAR-10 and ImageNet, ensembles achieve the highest accuracy under shift and outperform the other methods on the expected calibration error at larger shift, and dropout is consistently better than temperature scaling and the last-layer methods; on the MNIST out-of-distribution data (NotMNIST), most methods give high-confidence predictions that are confidently wrong (Section 4.1).

## Limits

The paper is a benchmark: it measures and compares methods on its own datasets, corruptions and shift intensities, and it derives no theory. Its conclusions are about the methods and datasets it tests; the ordering of the methods differs between MNIST, where stochastic variational inference does best, and CIFAR-10 and ImageNet, where ensembles do best (Section 4.2). The paper also notes that the expected calibration error is not the result of a decomposition of a proper scoring rule and has no corresponding proper scoring rule, and that a metric which is not a proper scoring rule admits trivial solutions that make it look optimal, for example returning the marginal probability for every instance.