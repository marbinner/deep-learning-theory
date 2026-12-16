---
type: result
summary: "On independent features with one linearly separable coordinate, rich-regime gradient flow on an infinite-width one-hidden-layer ReLU network converges to a function of that coordinate alone."
rigor: proved
kind: theorem
provenance: published
source: "[[morwani2023simplicity]]"
locator: "Theorem 4.1"
assumes: ["[[Independent features model with a linearly separable coordinate]]", "[[One-hidden-layer fully connected ReLU network]]", "[[Rich regime initialization of a one-hidden-layer network]]", "[[Infinite-width limit]]", "[[Cross-entropy loss]]", "[[Gradient flow (definition)]]", "[[Gradient flow converges in the independent features model]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]"]
shows: []
review: draft
---

Consider the independent features model of [[Independent features model with a linearly separable coordinate]], the one-hidden-layer ReLU network of [[One-hidden-layer fully connected ReLU network]], the initialization of [[Rich regime initialization of a one-hidden-layer network]], the infinite-width limit of [[Infinite-width limit]], the [[Cross-entropy loss]], the [[Gradient flow (definition)]], and the convergence condition of [[Gradient flow converges in the independent features model]]. The theorem says that the limit function depends only on the coordinate $x_1$ that is linearly separable: for any two inputs $x^{(1)}$ and $x^{(2)}$, replacing the coordinates orthogonal to $x_1$ of the first by those of the second leaves the network's output unchanged. Since another coordinate can perfectly classify the label, the data remain predictable from the part of the input the trained network ignores.

```quote
For any dataset in the IFM model with bounded density and bounded support, satisfying the above conditions and
$\gamma\geq 1$, if gradient flow for 1-hidden layer FCN under rich initialization in the infinite width limit with cross entropy loss converges and satisfies the technical conditions in Theorem E.1 [...] it converges to $\nu^{*}=0.5\delta_{\theta_{1}}+0.5\delta_{\theta_{2}}$ on ${\mathcal{S}}^{d+1}$, [...] This implies $f(\nu^{*},Px^{(1)}+P_{\perp}x^{(2)})=f(\nu^{*},x_{1}^{(1)})$ $\forall\;(x^{(1)},y^{(1)}),(x^{(2)},y^{(2)})\sim{\mathcal{D}}$,
where $P$ represents the (rank-1) projection matrix on first coordinate.
[...]
Moreover, since at least one of the coordinates $\{2,\ldots,d\}$ has disjoint support for $q_{i}(x_{i}|y=+1)$ and $q_{i}(x_{i}|y=-1)$, $P_{\perp}(x)$ can still perfectly classify the given dataset, thereby implying LD-SB.
```

> [!notation]
> - $P$ — the rank-one projection onto the linearly separable coordinate.
> - $P_\perp$ — the projection onto the orthogonal complement of $P$.

## Proof

The source proves the result in Appendix A.1 by combining the characterization of rich-regime gradient flow as a maximum-margin problem in the space of parameter distributions with the independent-features structure of the data; the resulting maximizer puts equal mass on two atoms aligned with the linearly separable coordinate and zero dependence on the other coordinates. The convergence condition of Theorem E.1 is taken from Chizat and Bach.

## Remarks

The source presents this as a rigorous definition and proof of low-dimensional simplicity bias for one-hidden-layer networks: the trained model is a function of a one-dimensional projection even when arbitrarily many other coordinates predict the label. The theorem is conditional on the convergence of gradient flow and on the bounded-density and bounded-support conditions, and it is for infinite width; the source also proves a lazy/NTK analogue for a point-mass dataset (Theorem 4.2).
