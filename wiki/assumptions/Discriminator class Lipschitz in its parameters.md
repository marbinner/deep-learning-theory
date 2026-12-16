---
type: assumption
summary: The discriminator class consists of functions from the input space to the unit interval, parametrized by p parameters, and Lipschitz with respect to those parameters.
axis: architecture
source: "[[arora2017generalization]]"
locator: "Section 3.3"
review: draft
---

The discriminator class is $\mathcal{F} = \{D_v : v \in \mathcal{W}\} \subset \{D : \mathbb{R}^d \to [0,1]\}$, where each discriminator has $p$ parameters $v \in \mathcal{W} \subset \mathbb{R}^p$, and there is a constant $J$ such that

$$\lVert D_v - D_{v'} \rVert_\infty \le J \lVert v - v' \rVert \qquad \text{for all } v, v' \in \mathcal{W}.$$

```quote
Further, $\mathcal{F}=\{D_{v},v\in\mathcal{V}\}$ is the class of discriminators that is $L$-Lipschitz with respect to the parameters $v$. As usual, we use $p$ to denote the number of parameters in $v$.
```

> [!notation]
> - $D_v$ — the discriminator of the class with parameter vector $v$.
> - $v$ — the parameter vector of a discriminator, in $\mathbb{R}^p$.
> - $\mathcal{W}$ — the set of allowed parameter vectors in $\mathbb{R}^p$.
> - $J$ — the Lipschitz constant of the map from parameters to discriminator values.

## Remarks

- The source writes the parameter set `\mathcal{V}`, the parameter `v`, and the parameter-Lipschitz constant `L`; this note writes the set $\mathcal{W}$ and the constant $J$, because $L$ is the depth of a network and $\mathcal{V}$ is the variance term of a risk in the wiki.
- The source assumes in Section 2 that the generator parameters lie without loss of generality in the unit ball and states this parameter-Lipschitz property for the generator and discriminator classes. This note records the discriminator part as a condition on the architecture; the input-Lipschitz property that appears in another part of the source is not assumed here.
