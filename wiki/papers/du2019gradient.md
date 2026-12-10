---
type: paper
title: "Gradient Descent Finds Global Minima of Deep Neural Networks"
authors: [Simon S. Du, Jason D. Lee, Haochuan Li, Liwei Wang, Xiyu Zhai]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML), PMLR 97:1675-1685"
arxiv: "1811.03804"
url: "https://proceedings.mlr.press/v97/du19c.html"
summary: Proves that randomly initialized gradient descent on a deep over-parameterized network with smooth activations reaches zero training loss at a linear rate, at a width exponential in depth and polynomial with residual connections.
review: draft
---

## What it shows

- With the squared loss and an activation that is Lipschitz with a Lipschitz derivative, gradient descent from a Gaussian initialization decreases the training loss geometrically to zero once every layer is wide enough and the learning rate is small enough; for a deep fully connected network the required width grows as two to the order of the depth (Theorem 5.1).
- The analysis rests on a recursively defined Gram matrix `K^{(H)}`, the last hidden layer's contribution to the tangent kernel, and on three facts: the Gram matrix at initialization is close to `K^{(H)}` (Lemma B.2), every weight matrix stays within a constant times $\sqrt{m}$ of its initialization in Frobenius norm throughout training (Lemma B.5), and the perturbation of the Gram matrix that this displacement causes is at most a quarter of the smallest eigenvalue (Lemma B.4).
- For a residual network whose branches are scaled by a constant over the depth and the square root of the width, the required width is only polynomial in the sample size and the depth, and so is the inverse of the step size; the loss decreases at the same geometric rate (Theorem 6.1). The difference is that the perturbation of the Gram matrix grows as $2^{O(H)}$ with the depth in the fully connected network and only as a polynomial in the residual one (Equations (4) and (5), Section 4).
- For a convolutional residual network the same conclusion holds with an extra factor that is polynomial in the number of pixels (Theorem 7.1).
- The smallest eigenvalue of the matrix `K^{(H)}` is strictly positive when the activation is analytic and not a polynomial and no two training inputs are parallel (Proposition F.1).

## Limits

The result is about the training loss and says nothing about the test loss; the authors list a guarantee of low test loss as future work (Section 8).
The required width is polynomial in the sample size but very large, and the authors note that realistic networks have a number of parameters, not a width, that is a large constant multiple of the sample size (Section 8).
The analysis is for gradient descent and not for stochastic gradient, which the authors expect to extend to stochastic gradient with the same rate (Section 8).
The activation is smooth, as softplus or sigmoid; the ReLU is not covered, and the authors' smoothness conditions are stated for a general activation.
