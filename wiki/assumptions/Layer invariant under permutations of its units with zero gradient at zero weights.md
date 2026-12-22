---
type: assumption
summary: The output of a layer is three times continuously differentiable in its weights, unchanged when its units are permuted, and has zero gradient in a unit whose weights are zero.
axis: architecture
source: "[[ziyin2026neural]]"
locator: "Definition 1, Property 1 and Theorem 1"
review: draft
---

A layer with scalar output $f(x;\theta)$ has $m$ units with weights $w_1, \dots, w_m \in \mathbb{R}^q$ that make up $\theta$, and

- $f(x;\theta)$ is three times continuously differentiable in $\theta$,
- $f(x;\theta)$ is unchanged when $w_1, \dots, w_m$ are permuted,
- $\nabla_{w_j} f(x;\theta) = 0$ whenever $w_j = 0$, for every unit $j$ and all values of the other units.

```quote
Zero gradient at zero (ZGZ): for any neuron $i$ and any $w_{j\neq i}$, $\nabla_{w_{i}}f_{x}(w_{1},\dots,w_{d})|_{w_{i}=0}=0$. [...] Let $f_{x}:\mathbb{R}^{p\times d}\to\mathbb{R}$ be a three times continuously differentiable model with respect to its neurons $W=(w_{1},\dots,w_{d})$, where $w_{i}\in\mathbb{R}^{p}$. Assume $f_{x}$ satisfies the permutation symmetry and the ZGZ conditions.
```

> [!notation]
> - $q$ — the number of trainable parameters of one unit.

## Remarks

- The source checks the conditions for the hidden layer of a perceptron with a smooth activation that vanishes at zero, for a convolutional layer, for the heads of an attention layer and for the experts of a mixture (its Section 3). A unit there holds its input and its output weights.
- A ReLU unit is not differentiable at zero, and a bias or a normalization layer breaks the conditions (its Limitations, item 2).
