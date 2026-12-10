---
type: paper
title: "Neural Ordinary Differential Equations"
authors: ["Ricky T. Q. Chen", Yulia Rubanova, Jesse Bettencourt, David Duvenaud]
year: 2018
venue: "Advances in Neural Information Processing Systems 31"
arxiv: "1806.07366"
summary: Replaces the discrete layers of a residual network by the solution of an ordinary differential equation through a black-box solver, trains it by the adjoint sensitivity method, and builds continuous normalizing flows.
review: draft
---

> [!notation]
> - $\mathbf{h}(t)$ — the hidden state of the residual network at layer or time $t$, as the source writes it.
> - $\mathbf{z}(t)$ — the state variable of the change-of-variables theorem, the source's $\mathbf{z}$.
> - $T$ — the terminal time of the flow.

## What it shows

- Takes the hidden-state recursion of a residual network, $\mathbf{h}_{t+1} = \mathbf{h}_t + f(\mathbf{h}_t, \theta_t)$, as an Euler discretization of a continuous transformation, and defines the output of the network as the solution at time $T$ of the initial value problem $\frac{d\mathbf{h}(t)}{dt} = f(\mathbf{h}(t), t, \theta)$ computed by a black-box ODE solver (Section 1, Eqs. (1) and (2)).
- Computes gradients through the solver by the adjoint sensitivity method: an augmented ODE solved backwards in time gives the gradient of the loss with respect to the state at the initial time and with respect to all parameters, at a cost linear in the problem size and without backpropagating through the operations of the solver (Section 2, Algorithm 1).
- Shows that training an ODE-Net costs constant memory in the number of layers, because no intermediate quantity of the forward pass is stored, and that the number of solver evaluations adapts to the input (Section 1).
- Reports on MNIST that an ODE-Net with six residual blocks replaced by one `ODESolve` module reaches 0.42% test error with 0.22M parameters, against 0.41% with 0.60M for the ResNet, and that the RK-Net variant reaches 0.47% with 0.22M (Section 3, Table 1); the number of function evaluations grows during training (Section 3, "Network Depth").
- Proves the instantaneous change of variables formula, $\frac{\partial \log p(\mathbf{z}(t))}{\partial t} = -\textnormal{tr}\bigl(\frac{df}{d\mathbf{z}(t)}\bigr)$, under uniform Lipschitz continuity of $f$ in $\mathbf{z}$ and continuity in $t$ (Theorem 1, proved in Appendix A), and builds continuous normalizing flows on it, with a log-determinant replaced by a trace and a cost linear in the number of hidden units (Section 4).
- States the conditions of its own scope: Picard's existence theorem gives a unique solution when the network has finite weights and Lipschitz nonlinearities such as tanh or relu; minibatching concatenates the states of the batch elements; the error tolerance is a user-chosen trade-off between speed and precision (Section 6).

## Limits

- The ODE-Net is a model family and a training method, not a limit theorem: the paper does not prove that a network of infinitely many layers converges to anything, and it says that "it's not clear how to define the 'depth' of an ODE solution" (Section 3, "Network Depth").
- The MNIST comparison is a single experiment on one dataset with one architecture family; the paper reports no theory for why the ODE-Net matches the ResNet at a third of the parameters.
- The adjoint method trades memory for computation: the backward pass is an extra ODE solve, and the paper's own corrected account (v6, after Vanni et al.) reports the backward pass needing a median of about 0.8 of the forward evaluations rather than half, for tolerances between 1e-5 and 1e-1 (Section 3, Figure 3c).
- The uniqueness and stability guarantees are those of the ODE solver under Lipschitz conditions; the paper notes that reconstructing a forward trajectory by running backwards can introduce numerical error, addressed by checkpointing (Section 6).