---
type: paper
title: "Gradient Descent with Early Stopping is Provably Robust to Label Noise for Overparameterized Neural Networks"
authors: [Mingchen Li, Mahdi Soltanolkotabi, Samet Oymak]
year: 2019
venue: "arXiv preprint, arXiv:1903.11680"
arxiv: "1903.11680"
summary: "Early-stopped gradient descent on a one-hidden-layer network with a constant fraction of corrupted labels per cluster predicts the true label near every cluster center; fitting a corrupted label close to a clean one costs weight norm."
review: draft
---

## What it shows

- On a [[Clusterable inputs with separated class labels|clusterable dataset]] with a [[Corruption on a fraction of the labels of every cluster|corrupted version]] of it at a constant level per cluster, a [[One-hidden-layer network with a fixed readout]] trained by [[Gradient descent (definition)|gradient descent]] on the [[Squared loss]] from a [[Gaussian initialization of the weights of a single-layer network|Gaussian initialization]], with the [[Step size of order the inverse square of the norm of the cluster centers over the sample size|learning rate]] and the [[Width above the fourth power of the number of clusters over the cluster eigenvalue|width]] the theorem fixes, predicts the [[Ground-truth label function]] at every input within the input noise of a cluster center after a stated number of steps, while its weights stay near the initialization (Theorem 2.2, stated as [[Early stopping predicts the true label near every cluster under constant corruption]]). The corruption level it allows is a constant fraction of the labels of every cluster.
- Fitting two nearby inputs with well-separated labels forces the weights away from the initialization: a network that reproduces two labels of size at least the label separation apart at two inputs of size at most the input noise apart must have moved from an i.i.d. Gaussian initialization by at least the label separation over the input distance, up to a constant that depends on the bound on the activation's derivatives and a term of its probability bound (Theorem 2.3, stated as [[Fitting one corrupted label close to a clean one moves the weights far from the initialization]]). More corruption within a fixed class forces a larger norm (Lemma 6.1).
- The proof mechanism is a low-rank Jacobian: on a clusterable dataset the clean residual aligns with the large singular subspace of the network Jacobian and the corruption with the small one, so gradient descent fits the clean labels in few iterations and overfits the noise only later (Section 2.2).
- Experiments on MNIST with a four-layer network and on CIFAR-10 with ResNet-20 show the predicted behaviour: with early stopping the MNIST test accuracy stays high at a significant amount of corruption (Figure 1(b)), the per-example loss distributions of clean and corrupted data on CIFAR-10 are approximately separated at 30% corruption and start to overlap at 50% (Figures 4(a), 4(b)), and the Jacobian of a binary CIFAR-10 task has only ten to twenty singular values above $0.1$ times the top one (Figure 4(c)) (Section 3).

## Limits

The main theorem is for a one-hidden-layer network with a fixed readout vector, a deterministic clusterable dataset on the unit sphere with balanced clusters, bounded activation derivatives, and a step size and width that the statement fixes; it says nothing about deeper networks, stochastic gradient descent, or data that is not clusterable. The authors list the extension to deeper architectures and to more complex data models as future work (Section 4).