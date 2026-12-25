---
type: paper
title: "Fluctuation-dissipation relations for stochastic gradient descent"
authors: [Sho Yaida]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1810.00004"
summary: Derives relations between averages over the stationary distribution of SGD that hold for any minibatch noise and any loss surface, and uses them to test whether training has become stationary and to lower the learning rate.
review: draft
---

## What it shows

The only assumption is that the parameters, with the velocity if there is momentum, have reached a stationary distribution under discrete steps with independent minibatches. The averages below are over this distribution and over the minibatch.

- **Plain SGD** (Section 2.1, Eqs. (8), (9) and (FDR1)): the mean gradient is zero, $\mathbb{E}\bigl[\theta \, \nabla\mathcal{L}^\top + \nabla\mathcal{L} \, \theta^\top\bigr] = \eta \, \mathbb{E}\bigl[g g^\top\bigr]$, and the trace of this is

$$\mathbb{E}\bigl[\theta^\top \nabla\mathcal{L}(\theta)\bigr] = \frac{\eta}{2} \, \mathbb{E} \lVert g \rVert^2 .$$

- **SGD with momentum** (Section 2.1, Eqs. (10), (11) and (FDR1'); derived in Appendix A): for the updates $u_{t+1} = \rho u_t + (1-\nu) g_t$ and $\theta_{t+1} = \theta_t - \eta u_{t+1}$,

$$\mathbb{E}\bigl[\theta^\top \nabla\mathcal{L}(\theta)\bigr] = \frac{(1+\rho)\,\eta}{2(1-\nu)} \, \mathbb{E} \lVert u \rVert^2 .$$

- **A second relation** (Section 2.2, Eq. (FDR2)) ties the mean squared norm of the full gradient to the Hessian and the second moment of the minibatch gradient, with corrections of higher order in $\eta$ from higher derivatives of the loss.
- In a multilayer perceptron on MNIST and a convolutional network on CIFAR-10, running averages of the two sides of the first relation converge to each other (Section 3.1). A schedule that lowers the learning rate when they agree reaches accuracies comparable to a preset schedule (Section 3.3).

## Limits

- The existence of a stationary distribution is assumed. The paper names a case without one: the cross-entropy loss without regularization, where the weights grow without bound (Section 2.3.4). Its experiments include an $\ell_2$ penalty in $\mathcal{L}$.
- The relations are necessary for stationarity and not sufficient (Section 2.1).
- The derivation takes independent minibatches at each step, and the experiments shuffle the data once per epoch (Sections 2 and 3).

> [!notation]
> - $g$ — the gradient of the loss on one minibatch.
> - $u$ — the velocity of SGD with momentum, which is minus the paper's `\mathbf{v}`.
> - $\rho$ — the momentum parameter (`\mu` in the paper).
> - $\nu$ — the dampening: the new gradient enters the velocity with the factor $1-\nu$.
