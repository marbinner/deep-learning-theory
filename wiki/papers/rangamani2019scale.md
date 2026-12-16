---
type: paper
title: "A Scale Invariant Flatness Measure for Deep Network Minima"
authors: [Akshay Rangamani, Nam H. Nguyen, Abhishek Kumar, Dzung Phan, Sang H. Chin, Trac D. Tran]
year: 2019
arxiv: "1902.02434"
summary: Defines a rescaling-invariant Hessian-based flatness measure on a quotient manifold of network parameters and finds large-batch minima sharper and less accurate.
review: draft
---

## What it shows

- For deep networks with positively homogeneous activations, layerwise positive rescalings with product one form an equivalence relation on the parameters, and the quotient has a differentiable manifold structure (Propositions 2.1 and 2.2).
- A layer-normalized Riemannian metric on the parameter space is constant on each equivalence class and descends to the quotient, making the spectral norm of the Riemannian Hessian of the loss a rescaling-invariant measure of flatness (Proposition 2.3 and Definition 3).
- The paper gives a Riemannian power method for estimating the spectral norm of the Riemannian Hessian from Hessian-vector products (Algorithm 1).
- In experiments on MNIST and CIFAR-10, large-batch minima have much larger invariant spectral norms and lower test accuracy than small-batch minima for every network and dataset tested (Section 4, Table 4). On MNIST the networks are a five-hidden-layer fully connected network and a LeNet-type convolutional network trained with Adam; on CIFAR-10 they are AlexNet-type and VGG16-type convolutional networks trained with SGD.
- The construction is extended to networks with bias terms by including the biases in the rescaling action (Section 2.1, Proposition 2.5).

## Limits

- The measure is a Hessian-based spectral norm on a quotient manifold; the paper does not prove a generalization bound from it. Its evidence is the correlation across large- and small-batch runs on two datasets.
- The experiments train with fixed learning rates for small and large batches (0.0001 and 0.001), and compute flatness on the empirical training loss with 10,000 CIFAR-10 examples because of memory limits (Section 4.2).
- The quotient construction assumes positively homogeneous activations and excludes layers that are not positively homogeneous; batch normalization is left out of the experiments (Section 4.1).
