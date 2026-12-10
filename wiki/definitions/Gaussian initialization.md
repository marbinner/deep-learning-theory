---
type: definition
kind: object
summary: Every entry of the weight matrices is drawn independently from the standard normal distribution, with unit variance, at initialization.
axis: initialization
source: "[[lewkowycz2020large]]"
locator: "Section 2"
review: draft
---

Every entry of the weight matrices of a [[Two-layer linear network (definition)|two-layer linear network]] is drawn independently from the standard normal distribution $\mathcal{N}(0, 1)$ at initialization, with unit variance and no rescaling by the width.

```quote
Here $n$ is the width (number of neurons in the hidden layer), $v\in\mathbb{R}^{n}$ and $u\in\mathbb{R}^{n\times d}$ are the model parameters (collectively denoted $\theta$), and $x\in\mathbb{R}^{d}$ is the training input.
At initialization, the weights are drawn from $\mathcal{N}(0,1)$.
```

## Remarks

- The source states the initialization of its model in the quoted passage, for the network whose function is `f(x) = n^(-1/2) v^T u x`, with the width `n`, the output weights `v` and the hidden weights `u`; see [[The curvature of the one-sample linear network falls during the catapult phase]] for how the parameters enter the function.
- This is the initialization of the solvable model of [[lewkowycz2020large]], not a general-purpose name for a scale: the experiments of that paper use NTK-normalized and LeCun initializations for their deep networks. A result that holds only at unit-variance initialization says so.
- The wiki also has [[Gaussian initialization of a fully connected network]], which adds the $1/\sqrt{m_{l-1}}$ rescaling of each layer; there is no rescaling here, and the two differ by that factor.
