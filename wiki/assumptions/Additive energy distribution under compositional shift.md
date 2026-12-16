---
type: assumption
summary: Inputs are generated from categorical attributes by an additive energy model, and train and test distributions differ only in which attribute combinations occur.
axis: data
source: "[[mahajan2024compositional]]"
locator: "Sections 2.1–2.2"
review: draft
---

An input has a vector of categorical attributes, each taking a finite number of values. The data are under an **additive energy distribution with compositional shift** when:

- the conditional density of inputs given attributes is additive energy: up to a partition function that depends only on the attribute vector, its negative logarithm is a sum of one energy term for each attribute;
- the test conditional equals the training conditional, on the Cartesian product of the training marginal supports; and
- the test attribute support is a subset of that Cartesian product and is not contained in the training attribute support.

```quote
- 1.

$p(x|z)=q(x|z),\forall z\in{\mathcal{Z}^{\times}}.$

- 2.

$\mathcal{Z}^{\mathsf{test}}\not\subseteq\mathcal{Z}^{\mathsf{train}}$ but
$\mathcal{Z}^{\mathsf{test}}\subseteq{\mathcal{Z}^{\times}}$.

The first point states that the conditional density of inputs conditioned on attributes remains invariant from train to test, which can be understood as the data generation mechanism from attributes to the inputs remains invariant. What changes between train and test is thus due to only shifting prior probabilities of attributes from $p(z)$ to $q(z)$. The second point specifies how these differ in their support: at test we observe novel combinations of individual attributes but not a completely new individual attribute. The task of compositional generalization is then to build classifiers that are robust to such compositional distribution shifts. [...] ### 2.2 Additive Energy Distribution

We assume that $p(x|z)$ is of the form of an additive energy distribution (AED):

$$p(x|z)=\frac{1}{\mathbb{Z}(z)}\exp\Big(-\sum_{i=1}^{m}E_{i}(x,z_{i})\Big)$$
```

## Remarks

- The source assumes each energy term is unrestricted apart from a finite partition function and that the conditional input support is the whole input space for every attribute vector (Section 2.2).
- [[mahajan2024compositional]] shows that exact extrapolation holds on the discrete affine hull of the training attribute vectors; the assumption above fixes the generative family and the shift but does not require the test support to lie in that hull.
