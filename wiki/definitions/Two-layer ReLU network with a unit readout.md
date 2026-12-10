---
type: definition
kind: object
summary: A two-layer ReLU network whose output is the sum of its first-layer units, with every second-layer weight equal to one and no biases.
axis: architecture
source: "[[safran2018spurious]]"
locator: "Section 1, Eqs. (1) and (2)"
models: ["[[Two-layer network]]"]
review: draft
---

A **two-layer ReLU network with a unit readout** of width $m$ gives an input $x \in \mathbb{R}^d$ the output

$$f(x;\theta) = \sum_{i=1}^{m} \varphi(w_i^\top x) ,$$

where $w_i \in \mathbb{R}^d$ is the weight vector of hidden unit $i$, $\theta$ collects the $w_i$, and $\varphi$ is the ReLU activation, the positive part of its argument. The second-layer weights are all fixed at one, so only the first layer is trained, and there is no bias and no factor in front of the sum.

```quote
In this paper, we focus on perhaps the simplest non-trivial ReLU neural networks, namely predictors of the form

$$\mathbf{x}\mapsto\sum_{i=1}^{k}[\mathbf{w}_{i}^{\top}\mathbf{x}]_{+}$$

for some $k>1$, where $[z]_{+}=\max\{0,z\}$ is the ReLU function, $\mathbf{x}$ is a vector in $\mathbb{R}^{d}$, and $\mathbf{w}_{1},\ldots,\mathbf{w}_{k}$ are parameter vectors.
```

## Remarks

- The source writes the width as `k` and the weights as `\mathbf{w}_i`; this note writes the width $m$ and the weights $w_i$, because the wiki uses $m$ for a width, and $k$ for an index or a count.
- The difference from [[Two-layer ReLU network with an unnormalized readout]] is that the second-layer weight is free there and fixed at one here; the source trains only the first layer, which is what makes the objective a function of the $w_i$ alone.
- The class of functions is contained in that of [[Two-layer ReLU network (definition)]]: dividing this sum by $\sqrt{m}$ and setting every second-layer weight to $\sqrt{m}$ gives the general form, and a general network with non-negative readouts is this class after the first-layer weights absorb the readouts. A negative readout is not, and the parameterization and the objective differ: here the sum is unnormalized and the second layer does not move.