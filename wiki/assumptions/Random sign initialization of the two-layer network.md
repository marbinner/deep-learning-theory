---
type: assumption
summary: The weights of the two-layer network are drawn independently with symmetric signs, the output weights at a small scale.
axis: initialization
source: "[[abbe2023leap]]"
locator: "Algorithm 1"
review: draft
---

The output weights of the two-layer network are drawn independently and uniformly from a pair of opposite values at a fixed scale, the biases independently and uniformly from a symmetric interval around zero, and each entry of the first-layer weight vectors independently and uniformly from a pair of opposite values whose size is one over the square root of the input dimension. The scale of the output weights is small: it goes to zero as the dimension grows in the source's choice of it.

```quote
Algorithm 1 Layerwise online-SGD with init scales $\kappa,\rho>0$, learning rates $\eta_{1},\eta_{2}>0$, step counts $\overline{T}_{1},\overline{T}_{2}>0$, second-layer ridge-regularization $\lambda_{a}>0$, and projection params $r,\Delta>0$ [...] $a^{0}_{j}\sim{\rm Unif}(\{\pm\kappa\})$, $b^{0}_{j}\sim{\rm Unif}([-\rho,+\rho])$, ${\bm{w}}_{j}^{0}\sim{\rm Unif}(\{\pm 1/\sqrt{d}\}^{d})$
```

## Remarks

- The distribution is symmetric, so the network's output is centred at zero at initialization, and the first-layer coordinates have variance $1/d$, so their squared norm is one in expectation.
- The scales are part of the run and are chosen with the other hyperparameters; the source makes the output weight of a neuron small so that the first phase is a search for the support before the output layer can fit anything (Algorithm 1 and Section 3).
- The sign of each neuron is what the theorem's sign condition at initialization refers to: the drift pushes a coordinate towards the sign its first-layer weight already has.
- It is the initialization of [[Layerwise projected online SGD]] and is assumed by the two results on leap-staircase targets.
