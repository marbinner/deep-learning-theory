---
type: paper
title: "Mechanism of feature learning in deep fully connected networks and kernel machines that recursively learn features"
authors: [Adityanarayanan Radhakrishnan, Daniel Beaglehole, Parthe Pandit, Mikhail Belkin]
year: 2022
venue: "arXiv preprint (a version of this work was published in Science 383(6690):1461-1467, 2024, DOI 10.1126/science.adi5639, under the title \"Mechanism for feature learning in neural networks and backpropagation-free machine learning models\")"
arxiv: "2212.13881"
summary: "Posits the Deep Neural Feature Ansatz, that each layer's weight Gram matrix is proportional to the average gradient outer product of the network at that layer, proves it in several limits, and builds the Recursive Feature Machine on it."
review: draft
---

## What it shows

- The Deep Neural Feature Ansatz: for every layer $i$ of a trained deep fully connected network, the neural feature matrix $W_i^\top W_i$ is proportional to the average gradient outer product of the sub-network above that layer, taken with respect to the input of the layer (Section 2, stated after Fig. 1).
- Empirical support: the first-layer neural feature matrix and the average gradient outer product of a trained network correlate above $0.97$ on four CelebA classification tasks, and the median correlation across layers of five-hidden-layer networks on 121 tabular classification tasks is above $0.85$ (Figs. 1 and 2).
- Provable cases (Table 1): exact proportionality at every step of gradient descent from zero initialization on one training sample (Proposition 1) and after one step on any number of samples (Proposition 2); linear activations at depth two with any number of steps, in the limit of infinite hidden width, the outer layer fixed i.i.d. and the first layer trainable (Proposition 3) and two steps with both layers trainable i.i.d. (Proposition 4); and, for ReLU, deep networks with the first layer fixed and arbitrary, Gaussian inputs, the gradient independence ansatz, and the widths of the layers above the first sent to infinity (Theorem 1), applied layer by layer.
- The Recursive Feature Machine (Algorithm 1): an algorithm that alternates kernel regression with a Mahalanobis kernel and an update of the feature matrix to the average gradient outer product of the fitted predictor, which gives feature learning to kernel machines; it achieves state-of-the-art results on two tabular benchmarks of over 150 datasets (Section 2.3).

## Limits

- The ansatz is proved only in the limits of Table 1: one or two steps of gradient descent, zero initialization, linear activations, or infinite widths of the layers above a fixed first layer with the gradient independence ansatz. For a finite network trained to convergence the paper reports correlations (median above $0.85$ on the tabular tasks), not a proof.
- The Recursive Feature Machine uses only first-layer features, however deep the network it imitates (Section 3, "The role of depth").
- The preprint of 2212.13881 is the version this wiki quotes; the published version of this work is "Mechanism for feature learning in neural networks and backpropagation-free machine learning models", Science 383(6690):1461-1467, 2024 (DOI 10.1126/science.adi5639, metadata from Crossref), whose full text was not opened (the publisher returned 403).