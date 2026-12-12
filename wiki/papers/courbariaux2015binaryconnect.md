---
type: paper
title: "BinaryConnect: Training Deep Neural Networks with binary weights during propagations"
authors: [Matthieu Courbariaux, Yoshua Bengio, Jean-Pierre David]
year: 2015
venue: "NIPS 2015"
arxiv: "1511.00363"
summary: Trains deep networks with binary weights during the forward and backward propagations, keeps real-valued weights for the updates, and reports that the noise regularizes and gives near state-of-the-art results on three image datasets.
review: draft
---

## What it shows

- Introduces BinaryConnect, which constrains the weights to plus or minus one during the forward and backward propagations and accumulates the SGD updates in a real-valued copy of the weights (Section 2, Algorithm 1).
- Defines deterministic binarization by the sign of the weight and stochastic binarization with probability `p = σ(w)`, where `σ` is the hard sigmoid `clip((x+1)/2, 0, 1)` (Section 2.2, Eq. 4).
- Reports lower test error with BinaryConnect than with the same networks and no regularizer on permutation-invariant MNIST, CIFAR-10 and SVHN, and reads the improvement as the noise of the binarization acting as a regularizer (Section 3, Table 2).

## Limits

- The evidence is experimental on three image-classification datasets; the paper proves no convergence or generalization guarantee for the method.
- The hard sigmoid enters only as the probability of the stochastic binarization. The paper reports no experiment that isolates its effect as an activation function, and no comparison of it with the logistic sigmoid beyond the statement that it is cheaper and performed well.
- The paper does not claim to introduce the hard sigmoid; it adopts the function and relates it to the hard tanh and to a bounded rectifier (Section 2.2).
