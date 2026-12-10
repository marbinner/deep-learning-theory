---
type: paper
title: "Stronger Generalization Bounds for Deep Nets via a Compression Approach"
authors: [Sanjeev Arora, Rong Ge, Behnam Neyshabur, Yi Zhang]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML 2018), PMLR 80:254-263"
arxiv: "1802.05296"
review: draft
summary: Proves generalization bounds for a classifier from the existence of a compressed classifier that agrees with it on the training set, and computes the compression of a deep network from noise-stability properties of its layers.
---

## What it shows

- States a compression framework: if a trained classifier $f$ is $(\gamma, S)$-compressible via a class of classifiers with $q$ parameters, each taking at most $r$ discrete values, then the compressed classifier has test error bounded by the margin training error of $f$ plus a term of order $\sqrt{q \log r / n}$ (Theorem 2.1). See [[A compressible classifier generalizes]].
- Shows that the framework recovers a recent norm-based generalization bound with an elementary proof (Theorem 2.2), by compressing each layer to a matrix of rank at most its stable rank divided by $\delta^2$, so that the resulting bound is stated in terms of the sum of the layers' stable ranks.
- Identifies four noise-stability properties of trained networks — layer cushion, interlayer cushion, activation contraction and interlayer smoothness — and proves that a fully connected network with those properties can be compressed by a randomized matrix projection, with a generalization bound in terms of the properties (Theorem 4.1, Lemma 3).
- Extends the compression and the bound to convolutional networks through `p`-wise independent compressed filters and a well-distributed Jacobian (Theorem 5.1).
- Reports on VGG-19 and AlexNet trained on CIFAR-10 that the layer cushion of the trained network is much larger than that of a random network, that the bound is orders of magnitude smaller than the earlier norm-based bounds, and that the bound improves during training though not to the level of the test error.

> [!notation]
> - $g_A$ — the compressed classifier: the member of the compressed class given by the parameter set $A$.
> - $A$ — the parameter set of the compressed classifier.
> - $q$ — the number of parameters in $A$.
> - $r$ — the number of discrete values each parameter of $A$ takes.
> - $\gamma$ — the margin and the agreement tolerance: the largest difference allowed between the scores of the trained and the compressed classifier on a training input, and the margin at which the training loss is measured.
> - $\delta$ — the relative threshold on the singular values that are removed when a layer is compressed in the proof of Theorem 2.2.

## Limits

The bound is on the compressed network $g_A$, not on the trained network $f$: the theorem gives no bound on the error of $f$ itself, and the paper says in the remark after Theorem 2.1 that closing the gap needs the noise-stability properties to hold on the whole domain rather than on the training set, which it leaves for future work. The compression is proved to exist and is computed from the training set; the paper does not prove that a standard training procedure finds a network with the noise-stability properties in general. The bound of Theorem 4.1 needs the four noise-stability properties as conditions, which the paper verifies empirically on two networks trained on CIFAR-10 and does not prove for trained networks in general. The paper ignores factors that depend on the depth and on the logarithm of the width when it compares its bound with earlier ones, as it says.
