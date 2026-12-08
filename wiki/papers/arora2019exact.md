---
type: paper
title: "On Exact Computation with an Infinitely Wide Neural Net"
authors: ["Sanjeev Arora", "Simon S. Du", "Wei Hu", "Zhiyuan Li", "Ruslan Salakhutdinov", "Ruosong Wang"]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1904.11955"
summary: Gives an exact dynamic-programming algorithm for the convolutional neural tangent kernel and a non-asymptotic proof that a wide trained ReLU network is the neural tangent kernel regression predictor.
review: draft
---

## What it shows

- Under gradient flow on the squared loss, the outputs of any network on the training set follow a linear equation whose matrix is the tangent kernel at the current parameters (Lemma 3.1).
- For ReLU, when the smallest hidden width is a sufficiently large polynomial in the inverse accuracy and in the logarithm of the inverse failure probability, the empirical tangent kernel is close to the limiting kernel at every pair of unit inputs, with probability close to one (Theorem 3.1).
- With ReLU, a small output multiplier, and a width that is a polynomial in the inverse accuracy, the depth, the inverse smallest eigenvalue of the limiting kernel matrix, the number of samples and the logarithm of the inverse failure probability, the prediction of the fully trained network is within the accuracy of the neural tangent kernel regression predictor (Theorem 3.2).
- An exact algorithm for the convolutional neural tangent kernel, with experiments on CIFAR-10: an 11-layer convolutional kernel with global average pooling reaches 77.43% accuracy, while the corresponding finite convolutional network reaches 82.92% (Table 1).

## Limits

- Theorem 3.2 bounds one test point at a time; a union bound covers finitely many. It requires a width polynomial in the number of samples and in the inverse smallest eigenvalue of the kernel matrix, and the network output is multiplied by a small constant so that it starts near zero.
- The exact convolutional kernel is specific to ReLU-like architectures, and its computation costs a polynomial in the number of images, their area and the depth (Section 4).
- The 5-6% gap between the convolutional kernel and the finite network is reported as an observation; the authors say it suggests that finite width has benefits and that the regime cannot fully explain neural networks yet.
