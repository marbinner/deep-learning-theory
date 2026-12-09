---
type: definition
kind: property
summary: A network whose output scales as the L-th power of a positive factor applied to all its parameters, as a network without bias terms does.
axis: architecture
source: "[[lyu2020gradient]]"
locator: "Eq. (1)"
review: draft
---

A network $\Phi$ with parameters $\theta$ is **positively homogeneous of order $L$**, or simply **homogeneous**, if for every input $x$ and every $s>0$,

$$\Phi(s\theta; x) = s^L \Phi(\theta; x) .$$

> [!notation]
> - $\Phi$ — the output of the network as a function of its parameters and its input.
> - $s$ — a positive factor by which all parameters are scaled.

## Remarks

- A fully connected or convolutional network with ReLU or LeakyReLU activations and no bias terms is homogeneous, with $L$ equal to the number of layers.
- A network with bias terms is not homogeneous: scaling the weights leaves the biases unchanged.
