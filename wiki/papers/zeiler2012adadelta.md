---
type: paper
title: "ADADELTA: An Adaptive Learning Rate Method"
authors: ["Matthew D. Zeiler"]
year: 2012
venue: "arXiv preprint"
arxiv: "1212.5701"
summary: Introduces ADADELTA, a per-dimension learning-rate method that accumulates squared gradients over an exponential window and replaces the learning rate by the root mean square of previous parameter updates.
review: draft
---

> [!notation]
> - $\rho$ — the decay rate of the running averages of the squared gradients and of the squared updates.
> - $\xi$ — the constant added under the square roots to condition them.

## What it shows

- **ADADELTA** (Section 3, Equations (8)–(14) and Algorithm 1): replaces AdaGrad's accumulated sum of squared gradients with an exponentially decaying average over a window, so that the denominator does not grow without bound, and replaces the global learning rate with the root mean square of the previous parameter updates, so that the method sets its step size per dimension without a learning rate chosen by hand.
- The step is presented as an approximation to the diagonal Newton step: the ratio of the root mean square of the previous updates to that of the gradients gives the update the units of the parameter, and the approximation is always positive, so the negative gradient direction is followed at every step (Section 3.2).
- On MNIST with tanh nonlinearities, 500 and 300 hidden units, mini-batches of 100 and 6 epochs, ADADELTA with $\rho = 0.95$ and $\xi = 10^{-6}$ reaches $2.00\%$ test error against $2.10\%$ for the method of Schaul et al.; with rectified linear units over 50 epochs it matches the fast initial convergence of AdaGrad and continues to improve, converging near the best performance of momentum (Section 4.1, Figure 1).
- Its two hyperparameters, the decay rate $\rho$ and the constant $\xi$, change the MNIST test error after 6 epochs by little, over the values reported in Table 2, while SGD, momentum and AdaGrad need their learning rate set to the right order of magnitude (Section 4.2, Tables 1 and 2).
- On a large-scale speech task with 4 hidden layers of 2560 units and 100 replicas it converges faster than AdaGrad initially and stays ahead of it in frame accuracy; with 200 replicas it converges quickly to the same frame accuracy as the other methods (Section 4.4, Figures 3 and 4).

## Limits

- The paper gives no convergence proof; it argues for the method by the units of its update and reports experiments on MNIST and one speech dataset.
- Momentum with a well-chosen learning rate reaches a better final solution than ADADELTA after many epochs, and the paper suggests that the absence of an explicit annealing schedule could be why; it suggests adding one as future work (Section 4.3).
- Near the end of training the effective step sizes converge to one, which the paper attributes to the constants dominating the vanishing gradients and updates; the parameter updates then tend to zero, acting as if an annealing schedule were present (Section 4.3, Figure 2).
