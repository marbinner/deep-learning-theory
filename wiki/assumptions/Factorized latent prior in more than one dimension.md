---
type: assumption
summary: The latent vector has more than one dimension and a distribution whose density is a product of one-dimensional densities of its coordinates.
axis: data
source: "[[locatello2019challenging]]"
locator: "Theorem 1"
review: draft
---

In a [[Causal representation model (definition)|causal representation model]], the latent variable $z \in \mathbb{R}^r$ has $r > 1$ dimension and its distribution admits a density that is the product of one-dimensional densities of the coordinates $z_1, \dots, z_r$.

```quote
For $d>1$, let ${\mathbf{z}}\sim P$ denote any distribution which admits a density $p({\mathbf{z}})=\prod_{i=1}^{d}p({\textnormal{z}}_{i})$.
```

## Remarks

The source states this as the hypothesis of Theorem 1, writing the latent dimension as `d`, which this wiki writes $r$ because $d$ is the input dimension. The assumption is on the `data`: it constrains the distribution of the latent variable to have a factorized density. The product form is the independence of the coordinates: the joint density is the product of their one-dimensional densities.
