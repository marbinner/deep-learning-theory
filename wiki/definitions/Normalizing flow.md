---
type: definition
kind: object
summary: A distribution obtained by pushing a base density through an invertible differentiable transformation, so that its density follows from the change of variables.
axis: architecture
source: "[[papamakarios2021normalizing]]"
locator: "Section 2.1, Eqs. (1)–(3)"
review: draft
---

A **normalizing flow** is a distribution over $x \in \mathbb{R}^d$ defined as the image of a base density $\rho$ under a transformation $T$:

$$x = T(z) \qquad \text{where} \qquad z \sim \rho .$$

The transformation $T$ is a bijection of $\mathbb{R}^d$ onto itself that is differentiable and has a differentiable inverse; the source calls such a map a diffeomorphism. The base density is a simple density on the same space, such as a standard Gaussian, and it has dimension $d$ because a diffeomorphism of $\mathbb{R}^d$ cannot reach a space of another dimension. As $T$ warps the space, the density of $x$ is the density of $z$ divided by the volume by which $T$ stretches a neighbourhood of $z$, which is the absolute value of the Jacobian determinant:

$$q(x) = \frac{\rho(z)}{\lvert \det J(z) \rvert} \qquad \text{where} \qquad z = T^{-1}(x),$$

and $J(z)$ is the Jacobian matrix of $T$ at $z$. The name refers to the opposite direction: running the flow backwards takes a sample of $q$ and normalizes it into a sample of $\rho$.

> [!notation]
> - $T$ — the transformation of the flow: a bijection of $\mathbb{R}^d$ that is differentiable with a differentiable inverse.
> - $z$ — the base variable, a point of $\mathbb{R}^d$ that $T$ transforms; $z = T^{-1}(x)$ is the point that the observed $x$ came from.
> - $\rho$ — the base density: the density of $z$ with respect to Lebesgue measure on $\mathbb{R}^d$.
> - $q$ — the density that the flow defines on $\mathbb{R}^d$, with respect to Lebesgue measure.
> - $J$ — the Jacobian matrix of the transformation at a point: its entry in row $i$ and column $j$ is $\partial T_i / \partial z_j$, evaluated at $z$.

```quote
The defining property of flow-based models is that the transformation $T$ must be invertible and both $T$ and $T^{-1}$ must be differentiable. Such transformations are known as diffeomorphisms and require that ${\mathbf{u}}$ be $D$-dimensional as well (Milnor and Weaver, 1997). Under these conditions, the density of ${\mathbf{x}}$ is well-defined and can be obtained by a change of variables (Rudin, 2006; Bogachev, 2007):

$${p}_{\mathrm{x}}({\mathbf{x}})={p}_{\mathrm{u}}({\mathbf{u}})\,\left|\det J_{T}({\mathbf{u}})\right|^{-1}\quad\text{where}\quad{\mathbf{u}}=T^{-1}({\mathbf{x}}).$$
```

## Remarks

- The source writes the base variable as `u`, its base density as `p_u`, the density of the flow as `p_x` and the dimension as `D`; this note writes them $z$, $\rho$, $q$ and $d$, because $p$ is the number of trainable parameters and `D` is not a size of this wiki.
- A flow is usually a composition of simple transformations, each invertible with a cheap Jacobian determinant. The composition of diffeomorphisms is a diffeomorphism, and the Jacobian determinant of the composition is the product of the determinants of the factors, so a composition is a flow in the sense of this definition. The survey defines it in Section 2.1 and builds flows this way in Section 3.
- The definition is a model class, not a trained model: any diffeomorphism gives a density, whether or not it is the one that training would find.