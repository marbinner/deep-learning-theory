---
type: result
summary: Any density that is positive everywhere with differentiable conditional distributions is the density of a flow with a triangular monotone transformation, for any base density with the same property.
rigor: proved
kind: theorem
provenance: published
source: "[[papamakarios2021normalizing]]"
locator: "Section 2.2, Eqs. (7)–(12)"
assumes: ["[[A density that is positive everywhere with differentiable conditionals]]", "[[Normalizing flow]]"]
independent-of: [target, initialization, objective, algorithm, regime]
shows: ["[[Universal density approximation]]"]
review: draft
---

Let $q$ be a density on $\mathbb{R}^d$ that is [[A density that is positive everywhere with differentiable conditionals|positive everywhere and has differentiable conditional probabilities]], and let $\rho$ be any base density with the same property. Then there is a [[Normalizing flow|flow]] with base density $\rho$ whose density is $q$:

$$q(x) = \frac{\rho(T^{-1}(x))}{\lvert \det J(T^{-1}(x)) \rvert} \qquad \text{for every } x \in \mathbb{R}^d .$$

The transformation $T$ can be taken to have a triangular Jacobian, with each coordinate a strictly increasing function of that coordinate and of the coordinates before it, and it is built from the conditional cumulative distribution functions of $q$ and of $\rho$. The class of flows therefore has the [[Universal density approximation|universal density approximation property]] for this class of densities.

```quote
The above argument shows that a flow-based model can express any distribution ${p}_{\mathrm{x}}({\mathbf{x}})$ (satisfying the conditions stated above) even if we restrict the base distribution to be uniform in $(0,1)^{D}$. We can extend this statement to any base distribution ${p}_{\mathrm{u}}({\mathbf{u}})$ (satisfying the same conditions as ${p}_{\mathrm{x}}({\mathbf{x}})$) by first transforming ${\mathbf{u}}$ to a uniform ${\mathbf{z}}\in(0,1)^{D}$ as an intermediate step.
```

## Proof

In the source, by construction (Section 2.2). The density is written as a product of its one-dimensional conditionals, $q(x) = \prod_i q(x_i \mid x_{<i})$. The map whose $i$-th coordinate is the conditional cumulative distribution function of $x_i$ given $x_{<i}$ sends $q$ to the uniform distribution on the open unit cube: its Jacobian is lower triangular with diagonal entries $q(x_i \mid x_{<i})$, whose product is $q(x)$. The same construction applied to the base density sends $\rho$ to the uniform distribution on the cube, and composing the inverse of the first map with the second sends $\rho$ to $q$. Each conditional cumulative distribution function is strictly increasing because the density is positive everywhere, and differentiable by the assumption, so the maps are diffeomorphisms and so is their composition $T$.

## Remarks

- The source writes the target density as `p_x`, the base density as `p_u` and the dimension as `D`; this note writes them $q$, $\rho$ and $d$, and quotes the source's symbols as code.
- The theorem is about representation and not about approximation: the transformation is chosen for the target, and no statement is made about how many layers a flow needs, or about whether training finds the transformation. The source says the same of its construction of autoregressive flows, that it "makes no guarantees about the flow's behavior in practice" (Section 3.1).
- The triangular form is what makes the Jacobian determinant tractable: the determinant of a triangular matrix is the product of its diagonal entries, so the cost is one derivative per coordinate. The construction is the one that autoregressive flows implement.