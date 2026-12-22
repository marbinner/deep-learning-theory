---
type: assumption
summary: The output of the network is homogeneous of some order at least one in the parameters and has a continuous gradient with respect to them.
axis: architecture
source: "[[gronich2026implicit]]"
locator: "Section 2.3, (M1) and (M2)"
implies: ["[[Homogeneous network]]", "[[Locally Lipschitz network output with a chain rule]]"]
review: draft
---

The network $\Phi$ is a [[homogeneous network]] of order $L \ge 1$, and for every input $x$ the output $\Phi(\theta; x)$ is continuously differentiable in the parameters $\theta$, at every point.

```quote
This includes (deep) linear networks, for which implicit bias has been extensively studied [...] but notably also models with smooth non-linear activations such as assumed in Chizat and Bach (2020). One example for an activation function that induces non-linear smooth homogeneous networks is $\text{ReLU}^{q}(z):=\max\{0,z\}^{q}$, for any constant $q>1$
```

## Remarks

- Deep linear networks meet the condition, and so do bias-free networks whose activation is the square or the squared ReLU. Networks with ReLU activations do not: their output has kinks.
- A continuously differentiable function is locally Lipschitz and obeys the chain rule, so the condition is stronger than [[Locally Lipschitz network output with a chain rule]].
- A network whose activation is homogeneous of order larger than one has an order $L$ that is larger than its number of layers.
