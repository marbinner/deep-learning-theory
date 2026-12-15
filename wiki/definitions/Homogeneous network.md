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

```quote
Here a neural network $\Phi$ is said to be (positively) homogeneous if there is a number $L>0$ (called the order) such that the network output $\Phi({\bm{\theta}};{\bm{x}})$, where ${\bm{\theta}}$ stands for the parameter and ${\bm{x}}$ stands for the input, satisfies the following: [...] $\forall c>0:\Phi(c{\bm{\theta}};{\bm{x}})=c^{L}\Phi({\bm{\theta}};{\bm{x}})\text{ for all }{\bm{\theta}}\text{ and }{\bm{x}}$. [...] It is important to note that many neural networks are homogeneous (Neyshabur et al., 2015a; Du et al., 2018). For example, deep fully-connected neural networks or deep CNNs with ReLU or LeakyReLU activations can be made homogeneous if we remove all the bias terms, and the order $L$ is exactly equal to the number of layers.
```

> [!notation]
> - $\Phi$ — the output of the network as a function of its parameters and its input.
> - $s$ — a positive factor by which all parameters are scaled.

## Remarks

- A fully connected or convolutional network with ReLU or LeakyReLU activations and no bias terms is homogeneous, with $L$ equal to the number of layers.
