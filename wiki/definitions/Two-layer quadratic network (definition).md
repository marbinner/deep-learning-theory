---
type: definition
kind: object
aliases: [Two-layer quadratic network]
summary: A two-layer network with no biases, a squared activation and the mean-field scaling of its two layers.
axis: architecture
source: "[[gromov2023grokking]]"
locator: "Section 2, Eqs. (1)-(4)"
models: ["[[Two-layer network]]"]
review: draft
---

A **two-layer quadratic network** is the [[Two-layer network (definition)|two-layer network]] of width $m$ with no biases, the activation $\varphi(z) = z^2$, the mean-field scaling of the source, and one output coordinate for each residue of the task:

$$h^{(1)}_k(x) = \frac{1}{\sqrt{d}} \sum_{j=1}^{d} W^{(1)}_{kj} x_j, \qquad z^{(1)}_k(x) = h^{(1)}_k(x)^2, \qquad f_q(x) = \frac{1}{m} \sum_{k=1}^{m} W^{(2)}_{qk} z^{(1)}_k(x),$$

for $k = 1, \dots, m$ and $q = 0, \dots, P-1$. The parameters are $W^{(1)} \in \mathbb{R}^{m \times d}$ and $W^{(2)} \in \mathbb{R}^{P \times m}$. The network is cubic in its parameters and quadratic in its inputs.

> [!notation]
> - $P$ — the modulus: the number of residues the task is defined on.
> - $q$ — the index of an output coordinate, one for each residue.
> - $h^{(1)}_k(x)$ — the pre-activation of hidden unit $k$ on the input $x$.
> - $z^{(1)}_k(x)$ — the activation of hidden unit $k$ on the input $x$.

```quote
We consider a two-layer MLP network without biases, given by [...] where $N$ is the width of the hidden layer, $D$ is the input dimension, and $\phi$ is an activation function. At initialization the weights are sampled from the standard normal distribution $W^{(1)},W^{(2)}\sim\mathcal{N}(0,1)$. [...] In passing, we note that, in the case of quadratic activation the full network function takes an even simpler form [...] This function is cubic in parameters and quadratic in its inputs.
```

## Remarks

- The source writes the width as `N`, the input dimension as `D` and the modulus, which is also the output dimension, as `p`; this wiki writes $m$, $d$ and $P$. The source's `\phi` is the wiki's $\varphi$.
- The scaling of the first layer by $1/\sqrt{d}$ and of the second by $1/m$ is the mean-field parametrization that the source chooses so that the analytic solution stays finite as the width grows.
- The source also uses other activations, including ReLU and GELU, for the observations it reports; the definition above is the case in which its analytic solution is derived.
