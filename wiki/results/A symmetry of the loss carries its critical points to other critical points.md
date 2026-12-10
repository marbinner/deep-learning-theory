---
type: result
summary: If a group acts on the parameter space and leaves the loss unchanged, then every critical point of the loss is carried by the group to other critical points, and a local minimum to a set of local minima of the same value.
rigor: proved
kind: proposition
provenance: published
source: "[[zhao2023symmetries]]"
locator: "Proposition 3.2"
about: ["[[Symmetries of the loss landscape]]"]
assumes: ["[[Loss invariant under a group action on the parameters]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
uses: ["[[Rescaling symmetry]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $G$ be a group that acts on the parameter space $\mathbf{Param}$ of a network and leaves its training loss $\mathcal{L}$ unchanged, as in [[Loss invariant under a group action on the parameters]]: $\mathcal{L}(\vartheta \cdot \theta) = \mathcal{L}(\theta)$ for every $\theta \in \mathbf{Param}$ and every $\vartheta \in G$. If $\theta^\star$ is a critical point of $\mathcal{L}$, then so is every parameter $\vartheta \cdot \theta^\star$ in its orbit; and if $\theta^\star$ is a local minimum, then so is every $\vartheta \cdot \theta^\star$, at the same value of the loss.

```quote
Suppose $G\times\mathbf{Param}\to\mathbf{Param}$ is a symmetry of $\mathcal{L}$ If $\theta^{*}$ is a critical point (resp. local minimum) of $\mathcal{L}$, then so is $g\cdot\theta^{*}$ for any $g\in G$
```

> [!notation]
> - $\vartheta$ — an element of the group $G$; it acts on the parameters, and $\vartheta \cdot \theta$ is the parameter it moves $\theta$ to.
> - $G$ — a group of invertible transformations of the parameter space; its elements act on the parameters.

## Proof

The source proves it in Appendix C.6: the differential of the action of $\vartheta$ carries the gradient of $\mathcal{L}$ at $\theta^\star$ to the gradient at $\vartheta \cdot \theta^\star$, so the gradient vanishes at one if and only if it vanishes at the other, and the same holds for the Hessian at a local minimum.

## Remarks

- The statement says nothing about the dimension of the set of critical points: a finite group, such as the permutation group of the hidden units, carries a minimum to finitely many isolated minima, and the source notes that a finite group "does not imply the presence of flat minima" ([[zhao2023symmetries]], Section 3.3). A continuous group does: its orbit through a minimum is a connected set of minima, and [[Symmetries of the loss landscape]] says what that set looks like in the loss.
- The conditions are on the loss alone, so the result holds whatever the data, the labels, the initialization, the algorithm and the regime, as long as the action is a symmetry of the loss of the network at hand. The condition `[[Loss invariant under a group action on the parameters]]` restricts the objective only in saying that such a symmetry exists; the architecture is left to the symmetry: the examples the source gives are the linear networks of the [[Deep linear network|deep linear network]] and the homogeneous activations of a two-layer network.
- Applying a symmetry changes the values of the conserved quantities of the flow ([[zhao2023symmetries]], Section 5), which is how the source uses the result to give coordinates along the flat minima.