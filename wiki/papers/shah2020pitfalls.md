---
type: paper
title: "The Pitfalls of Simplicity Bias in Neural Networks"
authors: [Harshay Shah, Kaustav Tamuly, Aditi Raghunathan, Prateek Jain, Praneeth Netrapalli]
year: 2020
venue: "NeurIPS 2020"
arxiv: "2006.07710"
summary: "Shows that SGD-trained networks rely exclusively on the simplest of several predictive features, both in a one-hidden-layer theorem and in experiments on synthetic and image data."
review: draft
---

## What it shows

- Proves that a one-hidden-layer ReLU network trained by mini-batch gradient descent with hinge loss on the LSN dataset, whose linear and 3-slab coordinates each perfectly predict the label, learns weights concentrated on the linear coordinate and of size $O(1/(\sqrt{dk}\log d))$ on the 3-slab coordinate (Theorem 1, Section 4.1, proof in Appendix F). See [[Mini-batch gradient descent on LSN learns only the linear coordinate]].
- Reports on LMS-5, MS-(5,7) and MNIST-CIFAR that fully connected, convolutional and recurrent models and several vision architectures trained by SGD rely exclusively on the simplest predictive feature and remain invariant to all complex predictive features, measured by randomized accuracy and AUC (Section 4.2, Figure 3 and Appendix C). See [[Trained models rely exclusively on the simplest of several predictive features]].
- Reports that the resulting simplicity bias causes poor out-of-distribution performance and vulnerability to small universal adversarial perturbations on the simplest feature (Section 4.3), and can hurt in-distribution generalization when the simplest feature is less predictive than a complex one (Section 5).

## Limits

- The theorem concerns the specific LSN data distribution, one-hidden-layer ReLU networks with fixed output weights and hinge loss; it does not cover deep networks or general data distributions.
- The experiments measure the features the source constructs in its synthetic and concatenated image datasets, and do not prove a general characterization of feature simplicity; the authors write that earlier notions of simplicity remain vague (Section 1).
