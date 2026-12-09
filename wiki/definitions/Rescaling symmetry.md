---
type: definition
kind: property
summary: A transformation of the parameters that leaves the loss unchanged, so that the parameters it moves all give the same value of the loss.
source: "[[zhao2023symmetries]]"
locator: "Definition 3.1"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let the loss $\mathcal{L}(\theta)$ of a network with parameters $\theta$ be acted on by a group $G$ of invertible transformations of the parameter space; the element of the group that moves $\theta$ is written before the dot in $\mathcal{L}(\,\cdot\,)$ below. The action is a **rescaling symmetry** of the loss if it leaves the loss invariant:

$$\mathcal{L}(\vartheta \cdot \theta) = \mathcal{L}(\theta) \qquad \text{for every } \theta \text{ and every } \vartheta \in G .$$

```quote
The action $G\times\mathbf{Param}\to\mathbf{Param}$ is a symmetry of $\mathcal{L}$ if it leaves the loss function invariant, that is [...]
```

> [!notation]
> - $G$ — a group of invertible transformations of the parameter space; its elements act on the parameters.
> - $\vartheta$ — an element of the group $G$; it acts on the parameters, and $\vartheta \cdot \theta$ is the parameter it moves $\theta$ to.

## Remarks

- For a [[deep linear network (definition)|deep linear network]] the rescalings that multiply one weight matrix by an invertible matrix and divide its neighbour by the same matrix are such a symmetry: the product of the matrices, and with it the function the network computes and the loss on it, is unchanged. The source gives this as its Example 3.2, where the group is the general linear group of the hidden width.
- A symmetry carries every critical point of the loss to other critical points, so the minima of the loss are not isolated points but extended flat directions, which the source calls flat minima (its Proposition 3.2).
- The source's definition is of a symmetry of any loss under any group action; the name here says the case this wiki is about, where the group acts by rescaling the parameters of a product of matrices.