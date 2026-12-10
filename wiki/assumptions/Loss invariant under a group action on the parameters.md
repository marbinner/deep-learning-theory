---
type: assumption
summary: The training loss is unchanged by every element of a group that acts on the parameter space of the network, so the action is a symmetry of the loss.
axis: objective
source: "[[zhao2023symmetries]]"
locator: "Definition 3.1"
review: draft
---

Let $G$ be a group that acts on the parameter space $\mathbf{Param}$ of the network, so that every $\vartheta \in G$ moves every $\theta \in \mathbf{Param}$ to a parameter $\vartheta \cdot \theta$, the action satisfying the unit and multiplication axioms of the group. The training loss $\mathcal{L}$ is **invariant under the action** if

$$\mathcal{L}(\vartheta \cdot \theta) = \mathcal{L}(\theta) \qquad \text{for every } \theta \in \mathbf{Param} \text{ and every } \vartheta \in G .$$

```quote
The action $G\times\mathbf{Param}\to\mathbf{Param}$ is a symmetry of $\mathcal{L}$ if it leaves the loss function invariant, that is [...]
```

> [!notation]
> - $\mathbf{Param}$ — the parameter space of the network, the set of its parameters.
> - $\vartheta$ — an element of the group $G$; it acts on the parameters, and $\vartheta \cdot \theta$ is the parameter it moves $\theta$ to.
> - $G$ — a group of invertible transformations of the parameter space; its elements act on the parameters.

## Remarks

- The action need not act on the parameters alone: the data-dependent actions of [[zhao2023symmetries]], Section 4 move the parameters and the input together and leave the loss unchanged for a batch of one example.
- The condition says that the symmetry exists; it does not say which group it is. The source's linear examples are the general linear group for a linear activation, the positive rescalings for a homogeneous activation such as ReLU, LeakyReLU being a special case (Example 3.4), the orthogonal group for a radial rescaling activation, and the finite permutation group of the hidden units, which is a symmetry but a $0$-dimensional one ([[zhao2023symmetries]], Section 3.3); Section 4 gives in addition a nonlinear, data-dependent action of the full general linear group that applies to many different activations.
- A statement under this condition holds for whatever loss the network is trained with, as long as the loss is built from the network output and the training data in the usual way and the action leaves the network function unchanged at every input; the [[Rescaling symmetry]] of a deep linear network is the example [[Balancedness and conservation laws]] works out.