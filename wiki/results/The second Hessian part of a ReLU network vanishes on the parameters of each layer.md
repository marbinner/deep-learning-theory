---
type: result
summary: "In a fully connected ReLU network of any depth, the second part of the Hessian is zero on the parameters of each single layer, so its fraction of negative eigenvalues is at most one minus the share of the largest layer."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
assumes: ["[[Rectified linear activation]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target", "initialization", "algorithm", "regime"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Jamming transition in neural networks]]", "[[Hessian spectrum]]"]
review: draft
---

Take a fully connected network whose hidden layers apply the [[Rectified linear activation|ReLU]], with a weight matrix $W^{(l)}$ and a bias $b^{(l)}$ in each of its layers $l = 1, \dots, L$. Let $N_l$ be the number of weights and biases of layer $l$, so that the network has $p = N_1 + \dots + N_L$ parameters. Train it on $n$ examples by the objective $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^n \ell(f(x_i;\theta), y_i)$, with a loss [[Loss continuously differentiable in the prediction|continuously differentiable in the prediction]]. Let $H_{\mathrm{p}} = \sum_{i=1}^n c_i \nabla_\theta^2 f(x_i;\theta)$ be the second part of its Hessian, with $c_i = \frac{1}{n}\partial_f \ell(f(x_i;\theta), y_i)$.

At a parameter $\theta$ at which no pre-activation of any layer on a training input is zero:

1. The quadratic form $v \mapsto v^\top H_{\mathrm{p}} v$ is zero on every vector $v$ that changes the parameters of one layer only: the diagonal block of $H_{\mathrm{p}}$ for each layer is zero. In particular the trace of $H_{\mathrm{p}}$ is zero, so $H_{\mathrm{p}}$ has a negative eigenvalue unless it is zero.
2. The number $p_-$ of negative eigenvalues and the number $p_+$ of positive eigenvalues are each at most $p - \max_l N_l$. So the fraction of negative eigenvalues is at most $C_0 = p_-/p \le 1 - \max_l N_l / p$.

> [!notation]
> - $N_l$ — the number of weights and biases of layer $l$.
> - $c_i$ — the weight of example $i$ in the second part of the Hessian, $\frac{1}{n}$ times the derivative of its loss in the prediction.
> - $H_{\mathrm{p}}$ — the second part of the Hessian of the objective, the sum over the examples of $c_i$ times the Hessian of the network's output in the parameters.
> - $p_-$ — the number of negative eigenvalues of $H_{\mathrm{p}}$.
> - $p_+$ — the number of positive eigenvalues of $H_{\mathrm{p}}$.
> - $C_0$ — the fraction $p_-/p$ of negative eigenvalues of $H_{\mathrm{p}}$.
> - $v$ — a vector of changes to the parameters.
> - $U$ — the span of the eigenvectors of $H_{\mathrm{p}}$ with negative eigenvalues, used in the proof.
> - $Z$ — the vectors that change the parameters of one layer only, used in the proof.

## Proof

**Item 1.** Fix a layer $l$ and the parameters of all other layers. No pre-activation of a training input is zero at $\theta$, so near $\theta$ each pre-activation keeps its sign, and each unit of each hidden layer either passes its pre-activation on or returns zero, the same for all nearby parameters.

- The input to layer $l$ does not depend on the parameters of layer $l$.
- The pre-activation of layer $l$ is $W^{(l)}$ times that input plus $b^{(l)}$, an affine function of the parameters of layer $l$.
- Every later layer multiplies by a fixed pattern of zeros and ones, then applies its own fixed affine map.

So near $\theta$ the output $f(x_i;\theta)$ is an affine function of the parameters of layer $l$. Its second derivatives within layer $l$ are zero, and so is the diagonal block of each $\nabla_\theta^2 f(x_i;\theta)$ and of $H_{\mathrm{p}}$ for that layer. The trace of $H_{\mathrm{p}}$ is the sum of the traces of these blocks, which is zero. A symmetric matrix with zero trace that is not zero has eigenvalues of both signs.

**Item 2.** Let $U$ be the span of the eigenvectors of $H_{\mathrm{p}}$ with negative eigenvalues, of dimension $p_-$. Let $Z$ be the vectors that change the parameters of layer $l$ only, of dimension $N_l$. If $p_- + N_l > p$, the two subspaces share a vector $v \neq 0$. Then $v^\top H_{\mathrm{p}} v < 0$ because $v$ lies in $U$, and $v^\top H_{\mathrm{p}} v = 0$ by item 1 because $v$ lies in $Z$. This is a contradiction, so $p_- \le p - N_l$ for every layer. The same argument with the positive eigenvalues bounds $p_+$.

## Remarks

- **Two cases.**
  - With one hidden layer of width $m$ on inputs of dimension $d$, and no bias on the output, the hidden layer has $m(d+1)$ parameters out of $m(d+2)$. The bound is $C_0 \le 1/(d+2)$, which [[At a smooth local minimum of a two-layer ReLU network the second part of the Hessian vanishes]] shows is reached by the spectrum unit by unit.
  - With two hidden layers of width $m$ on inputs of dimension $d = m$, and a bias in every layer, $p = (m+1)(2m+1)$ and the largest layer has $m(m+1)$ parameters. The bound is $C_0 \le (m+1)/(2m+1)$, which tends to $1/2$ as the width grows.
- **What it says about the conjecture.** [[The second Hessian part has a finite fraction of negative directions]] asks for a lower bound on $C_0$. This result gives only an upper bound, so it neither supports nor contradicts the conjecture for networks with more than one hidden layer. It shows that $C_0 = 1/2$, the value that [[spigler2020jamming]] reports for ReLU, is out of reach unless no layer holds more than half of the parameters. The source's own argument for a symmetric spectrum (its Appendix A.2) averages over random labels. Item 1 shows only that the eigenvalues sum to zero, for every dataset.
- Item 1 holds for any activation that is linear on each piece, such as the leaky ReLU: the proof uses only that each unit acts linearly near $\theta$.
