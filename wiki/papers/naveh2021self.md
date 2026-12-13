---
type: paper
title: "A self consistent theory of Gaussian Processes captures feature learning effects in finite CNNs"
authors: [Gadi Naveh, Zohar Ringel]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.04110"
summary: A self-consistent Gaussian process theory predicts the outputs of finite convolutional networks trained with noisy gradient descent far from the Gaussian process limit, verified on a two-layer linear teacher-student CNN.
review: draft
---

A theory of the outputs of finite deep networks trained with noisy gradient descent, weight decay and the mean squared error loss: the ensemble mean predictor is Gaussian process regression on a target shifted by a term determined self-consistently by the higher cumulants of the network at initialization (Eqs. 5, 7, 8). The theory is worked out on a two-layer linear convolutional teacher-student model, where the Gaussian process of the student "fails to take advantage of the weight sharing property of the underlying CNN" (Section IV.1), and predicts the agreement of the trained networks with their teacher, well away from the Gaussian process limit (small number of channels), against simulations.

## What it shows

- For a large training set, the mean predictor of a finite network trained with noisy gradient descent, weight decay and the mean squared error loss is Gaussian process regression on a shifted target, the shift given by self-consistent equations over the cumulants of the network's output prior (Section III, Eqs. 5, 7, 8).
- On a two-layer linear CNN teacher-student model with a teacher that has weight sharing, the finite CNN outperforms its Gaussian process counterpart by a large margin, and the theory predicts the agreement with the teacher from the number of channels; the authors attribute the gap to feature learning, which the Gaussian process cannot do because it does not represent the weight sharing of the teacher (Section IV.4).
- A sharp phase transition between a feature learning regime and a lazy regime, in the spectrum of the hidden-weight covariance of an ensemble of such networks, at a critical number of channels (Section IV.4, Eq. 18).

## Limits

The theory is a saddle-point approximation with numerically solved self-consistent equations, not a theorem, and its quantitative verification is on toy models: a two-layer linear CNN, on which the agreement with the simulations is plotted, and a non-linear two-layer fully connected network with quadratic activation, on which the numerical solution captures the $n = 2d$ threshold that the Gaussian process overlooks (Sections IV.3, IV.5, V). The arXiv version of the paper carries no experiment on a real dataset. The NeurIPS camera-ready adds one — its abstract says the authors "have numerical evidence demonstrating that the assumptions required for our theory hold true in more realistic settings (Myrtle5 CNN trained on CIFAR-10)" — and the note does not quote it, because its `arxiv` identifier points at the version without that sentence. The paper does not measure an accuracy gap of a trained convolutional network with a rectified linear activation on a real dataset against the Gaussian process of its infinite-channel limit.
