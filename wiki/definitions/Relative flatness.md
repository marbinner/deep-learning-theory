---
type: definition
kind: quantity
summary: A Hessian-based flatness measure weighted by inner products of parameter rows, invariant to layerwise and neuron-wise reparameterization after feature normalization.
source: "[[petzka2021relative]]"
locator: "Definition 3 and Theorem 4"
about: ["[[Flat minima]]"]
review: draft
---

Let a model be $f(x; \mathbf{w}) = h(\mathbf{w} \psi(x))$, where $\mathbf{w} \in \mathbb{R}^{d \times m}$ is a parameter matrix, $\psi$ is a feature map, and $h$ is twice differentiable. For a twice differentiable loss and a sample $S$, let $H_{s,s'}(\mathbf{w}, \psi(S))$ be the Hessian block of the empirical risk with respect to rows $s$ and $s'$ of $\mathbf{w}$, and let $\mathbf{w}_s$ be the $s$-th row. The **relative flatness** is

$$\kappa^{\psi}_{\operatorname{Tr}}(\mathbf{w}) = \sum_{s,s'=1}^{d} \langle \mathbf{w}_s, \mathbf{w}_{s'} \rangle \operatorname{Tr}\bigl(H_{s,s'}(\mathbf{w}, \psi(S))\bigr).$$

> [!notation]
> - $\mathbf{w}$ — the parameter matrix of the layer, with rows $\mathbf{w}_s$.
> - $h$ — the output function applied to the product of the parameter matrix and the feature vector.
> - $\psi$ — the feature map from inputs to the layer; the source writes it `\phi`.
> - $\kappa^{\psi}_{\operatorname{Tr}}$ — the relative flatness of the layer.
> - $s, s'$ — row indices of the parameter matrix.
> - $\operatorname{Tr}$ — the trace of a matrix.

```quote
#### Definition 3 .

For a model $f(x,\mathbf{w})=g(\mathbf{w}\phi(x))$, $\mathbf{w}\in\mathbb{R}^{d\times m}$, with a twice differentiable function $g$, a twice differentiable loss function $\ell$ and a sample set $S$, relative flatness is defined by

$$\kappa^{\phi}_{Tr}(\mathbf{w}):=\sum_{s,s^{\prime}=1}^{d}\langle\mathbf{w}_{s},\mathbf{w}_{s^{\prime}}\rangle\cdot Tr(H_{s,s^{\prime}}(\mathbf{w},\phi(S))),$$

(9)

where $Tr$ denote the trace and $\langle\mathbf{w}_{s},\mathbf{w}_{s^{\prime}}\rangle=\mathbf{w}_{s}\mathbf{w}_{s^{\prime}}^{T}$ the scalar product of two row vectors.
```

## Remarks

- For a linear model with squared loss, relative flatness reduces to a constant times the squared parameter norm, the ridge penalty (Section 3).
- The measure is invariant to layerwise reparameterization; after preprocessing the feature layer with the sample variances, it is also invariant to neuron-wise reparameterization (Theorem 4).
- The source evaluates the measure at a chosen layer decomposition of the network; the penultimate layer is its main empirical setting.
