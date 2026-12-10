---
type: definition
kind: object
summary: A network that maps each element of a set through a shared perceptron, sums the results, and maps the sum through a second perceptron.
axis: architecture
architectures: ["[[Equivariant networks]]"]
source: "[[zaheer2017deep]]"
locator: "Section 3.1"
review: draft
---

A **sum-decomposition architecture** is a network that computes a [[Sum-decomposition]]: a shared multilayer perceptron $\psi$ maps every element of the set to a vector in the latent space $\mathbb{R}^q$, the vectors are summed over the elements, and a second multilayer perceptron $\rho$ maps the sum to the output. The latent dimension $q$ is the output width of the first perceptron; the depth and width of the network are those of the two perceptrons.

```quote
The structure of permutation invariant functions in Theorem 2 hints at a general strategy for inference over sets of objects, which we call DeepSets. Replacing $\phi$ and $\rho$ by universal approximators leaves matters unchanged, since, in particular, $\phi$ and $\rho$ can be used to approximate arbitrary polynomials. Then, it remains to learn these approximators, yielding in the following model: [...] Each instance $x_{m}$ is transformed (possibly by several layers) into some representation $\phi(x_{m})$. [...] The representations $\phi(x_{m})$ are added up and the output is processed using the $\rho$ network in the same manner as in any deep network (e.g. fully connected layers, nonlinearities, etc.).
```

## Remarks

- The network is permutation invariant by construction: the sum does not depend on the order of the elements. It is the architecture that the theorems on this page call universal, or not, depending on the latent dimension.
- The source calls the architecture DeepSets and writes `\phi` for the per-element perceptron; this wiki writes $\psi$, because $\varphi$ is the activation.
- The architecture returns one value for the whole set, not one output per element. The equivariant family of [[segol2020universal]] (its Equations 7 and 8) is a different family, of which [[PointNet]] is the case with no mixing between elements.
