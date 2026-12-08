---
type: paper
title: "Gradient Descent on Neural Networks Typically Occurs at the Edge of Stability"
authors: [Jeremy M. Cohen, Simran Kaur, Yuanzhi Li, J. Zico Kolter, Ameet Talwalkar]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2103.00065"
doi: 10.48550/arXiv.2103.00065
summary: Shows empirically that full-batch gradient descent on neural networks raises the sharpness to two over the step size and then keeps it there while the loss falls non-monotonically.
review: draft
---

## What it shows

- Across fully connected, convolutional, residual and transformer architectures, and on image classification, language modelling and synthetic regression, full-batch gradient descent with step size $\eta$ increases the sharpness until it reaches $2/\eta$ and then has it hover at or just above that value.
- Before reaching $2/\eta$, the sharpness tends to increase; the authors call this [[progressive sharpening]].
- At the edge of stability the training loss decreases non-monotonically over short timescales but consistently over long timescales.
- The same threshold appears with momentum, at the maximum stable sharpness the paper derives for Polyak and Nesterov momentum.
- On standard architectures on CIFAR-10, step sizes small enough to avoid the edge of stability are much slower; for a VGG with batch normalization the paper compares more than 16,000 iterations at a stable step size with 329 at the edge-of-stability step size.
- On a quadratic objective, gradient descent diverges along any Hessian eigenvector whose eigenvalue exceeds $2/\eta$.

## Limits

- The characterization is empirical and is stated for full-batch gradient descent. During stochastic gradient descent the sharpness does not settle at a fixed value in the same way.
- With cross-entropy loss the sharpness often drops near the end of training, as the margins grow.
- For shallow or wide networks, or easy datasets, the sharpness may rise only a little, and stable step sizes may be reasonable.
- The paper does not claim that the sharpness is related to generalization.
