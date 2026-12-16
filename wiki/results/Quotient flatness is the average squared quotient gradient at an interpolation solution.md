---
type: result
summary: At an interpolation solution of the empirical square loss, quotient flatness equals the average over training examples of the squared quotient-gradient norm of the sample outputs.
rigor: proved
kind: theorem
provenance: published
source: "[[miyagawa2026symmetry]]"
locator: "Proposition 1"
assumes: ["[[Function-preserving group action on the parameters]]", "[[Interpolation solution of the square loss]]"]
uses: ["[[Quotient flatness]]"]
independent-of: [data, target, initialization, algorithm, regime]
quantity: ["[[Quotient flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

Let $[\theta_\star]$ be an [[Interpolation solution of the square loss]] on the quotient manifold $\mathcal{M}$ of a [[Function-preserving group action on the parameters]]. Then the [[Quotient flatness]] at $[\theta_\star]$ equals

$$\mathrm{Flat}^{Q}([\theta_\star]) = \frac{1}{n}\sum_{i=1}^{n} \lVert a_i^Q \rVert_{g^Q}^2,$$

where $a_i^Q$ is the quotient gradient of the $i$-th sample output at $[\theta_\star]$ and the norm is taken with respect to the quotient metric $g^Q$.

> [!notation]
> - $\mathcal{M}$ — the quotient manifold of parameter classes.
> - $Q$ — a superscript marking quotient quantities.
> - $a_i^Q$ — the quotient gradient of the $i$-th sample output at $[\theta_\star]$.
> - $g^Q$ — the Riemannian metric on the quotient manifold.
> - $\bar f$ — the quotient model, as in [[Quotient flatness]].

```quote
#### Proposition 1 (Quotient flatness identity)

Let $[\theta_{\star}]\in\mathcal{M}$ be an interpolation solution. Then,
$\mathrm{Flat}^{Q}([\theta_{\star}])=\frac{1}{n}\sum_{i=1}^{n}\|a_{i}^{Q}\|_{g^{Q}}^{2}.$
The proof is provided in Appendix 0.A.1.
```

## Proof

The source differentiates the empirical square loss on the quotient twice at an interpolation solution. The residual $\bar f_i([\theta_\star]) - y_i$ vanishes, so the second-derivative term proportional to the residual drops out and the trace of the Hessian becomes the average of the squared norms of the quotient gradients $a_i^Q$ (Appendix 0.A.1).

## Remarks

- The identity is specific to the square loss and to an interpolation solution; the source states that cross-entropy introduces a curvature-residual term that breaks the exact identity (Section 6).
- The source calls the identity the symmetry-aware counterpart of the standard Hessian-trace notion of flatness.
