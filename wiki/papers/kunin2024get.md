---
type: paper
title: "Get rich quick: exact solutions reveal how unbalanced initializations promote rapid feature learning"
authors: ["Daniel Kunin", "Allan Raventós", "Clémentine Dominé", "Feng Chen", "David Klindt", "Andrew M. Saxe", "Surya Ganguli"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2406.06158"
doi: "10.52202/079017-2580"
summary: "Solves the gradient flow of a linear network with one hidden unit exactly for whitened inputs, and explains with a conserved balance of the layers when linear and ReLU networks learn features and how fast."
review: draft
---

## What it shows

- **Section 3 and Appendix A**: the network $f(x) = a w^\top x$ on the squared error, trained by gradient flow with a learning rate of its own for each layer. With $\eta_a$ and $\eta_w$ for these rates, the balance $\delta = \eta_w a^2 - \eta_a \lVert w \rVert^2$ is conserved on any data. For whitened inputs, $X^\top X = I_d$, the signed norm $a \lVert w \rVert$ and the cosine of the angle between $w$ and the least-squares solution follow a closed pair of equations (Equation 2). Appendix A.2 solves them for a zero, a positive and a negative balance.
- **What the balance does to this unit** (Section 3): with a large positive balance the direction aligns fast and the tangent kernel hardly moves, so learning is lazy. With a zero balance norm and direction both change, and the kernel with them. With a large negative balance the norm fits first at a fixed direction, and the direction aligns after a delay that grows with $\lvert \delta \rvert$.
- **Theorem 3.1**: for inputs of low rank, if gradient flow reaches a solution that fits the data and the product $a w$ is never zero on the way, this solution minimizes, among all that fit the data, an explicit function that depends on the balance and on the direction of the start.
- **Section 5**: in a two-layer network without biases whose activation is piecewise linear, such as the ReLU, each hidden unit has a conserved balance of its own, and its signed norm and direction obey Equation 10. With a large positive balance the direction turns quickly, and the faster the smaller the start is, so the activation patterns change while the weights move little: rapid feature learning. With a large negative balance the directions, the activation patterns and the kernel stay fixed at first.
- **Figure 6**: in experiments, a smaller start of the first layer relative to the rest lowers the number of examples needed on hierarchical data and shortens the time to grokking in modular arithmetic.

## Limits

- The exact solution is for one linear unit and whitened inputs. For ReLU networks there is none: each unit has a conserved balance, but the units act on one another through the residual, and the regimes of Section 5 are read off approximations for a large positive, a zero and a large negative balance, and are not theorems.
- In linear networks an unbalanced start does not speed up feature learning. The paper finds rapid feature learning there from balanced starts only (Section 1).
- The theory does not cover deeper nonlinear networks. It also leaves out the finite step and the noise of SGD, which break the conservation law (Section 6).

> [!notation]
> - $a$ — the output weight of the hidden unit.
> - $\delta$ — the balance: the squared output weight times the learning rate of the input weights, minus the squared norm of the input weights times the learning rate of the output weight.
