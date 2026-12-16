---
type: result
summary: Under balanced local covering, gauge-fixing, nonzero training inputs, a Lipschitz bounded target, a bounded quotient model and local affinity, population square loss is bounded by quotient flatness plus covering terms.
rigor: proved
kind: theorem
provenance: published
source: "[[miyagawa2026symmetry]]"
locator: "Theorem 5.1"
assumes: ["[[Function-preserving group action on the parameters]]", "[[Interpolation solution of the square loss]]", "[[Balanced local covering of the input distribution]]", "[[Lipschitz and bounded target function]]", "[[Bounded quotient model]]", "[[Locally affine quotient model]]", "[[Local gauge-fixing section with first-layer factorization]]", "[[Nonzero training inputs]]"]
uses: ["[[Quotient flatness]]"]
independent-of: [initialization, algorithm, regime]
quantity: ["[[Quotient flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

Let $[\theta_\star]$ be an [[Interpolation solution of the square loss]] on the quotient manifold of a [[Function-preserving group action on the parameters]], and suppose the balanced local covering, Lipschitz target, uniformly bounded target and quotient model, local affinity, local gauge-fixing section with first-layer factorization and gradient-control inequality, and nonzero training inputs ($\rho \neq 0$) conditions hold. Then the population square loss of the quotient model is bounded by a constant times the [[Quotient flatness]] plus terms that depend on the covering radius, the target Lipschitz constant and the uncovered mass:

$$\mathbb{E}_{x \sim \mathcal{D}}\bigl[(\bar f_{[\theta_\star]}(x) - f^\star(x))^2\bigr] \le 2\nu\varepsilon^2\left(\frac{\Lambda_\star^2 C_{\mathrm{sec}}^2}{\rho^2}\mathrm{Flat}^Q([\theta_\star]) + L_\star^2\right) + 4M^2\delta.$$

> [!notation]
> - $\bar f$ — the quotient model.
> - $\nu, \varepsilon, \delta$ — the constants of the balanced local covering condition; $\varepsilon$ is also the radius of the neighborhoods on which the quotient model is affine.
> - $\Lambda_\star$ — the operator norm of the first-layer weight block at the gauge-fixed representative.
> - $C_{\mathrm{sec}}$ — the constant bounding the first-layer gradient by the quotient gradient in the source's section.
> - $\rho$ — the minimum Euclidean norm of the training inputs.
> - $L_\star$ — the Lipschitz constant of the target.
> - $M$ — the uniform bound on the quotient model and the target.

```quote
#### Theorem 5.1 (Quotient flatness implies generalization)

Under the assumptions above, define $\mathcal{E}_{\mathrm{gen}}([\theta_{\star}]):=\mathbb{E}_{X\sim\mathbb{P}_{X}}\bigl[(\bar{f}_{[\theta_{\star}]}(X)-f^{\star}(X))^{2}\bigr]$, and we have

$\displaystyle\mathcal{E}_{\mathrm{gen}}([\theta_{\star}])\leq 2\nu\varepsilon^{2}\left(\frac{\Lambda_{\star}^{2}C_{\mathrm{sec}}^{2}}{\rho^{2}}\mathrm{Flat}^{Q}([\theta_{\star}])+L_{\star}^{2}\right)+4M^{2}\delta.$

(14)

The proof is provided in Appendix 0.A.7.
```

## Proof

The source first converts quotient flatness into a bound on the average squared input gradient at the training inputs using the local gauge-fixing section, first-layer factorization, gradient-control inequality, and $\rho \neq 0$ (Theorem 4.1), then uses local affinity to bound the prediction error inside each covering ball by the gradient times the radius, and finally bounds the error outside the union of balls by the boundedness of the model and the target and the uncovered mass $\delta$ (Appendix 0.A.7).

## Remarks

- The bound is linear in quotient flatness and therefore, by the stability bound of Theorem 4.2, in $2B/\eta$ (Corollary 2).
- The source states that the balanced local covering condition is restrictive when high-dimensional data are diffuse, and that the theorem assumes square loss and interpolation.
