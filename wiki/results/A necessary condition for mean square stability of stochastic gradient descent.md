---
type: result
summary: The mean square stability threshold of stochastic gradient descent is at most two explicit bounds in the sharpness of the minimum, the variance of the per-sample curvature along its top direction and the batch size.
rigor: proved
kind: proposition
provenance: published
source: "[[mulayoff2024exact]]"
locator: "Proposition 9"
assumes: ["[[Interpolating minimum (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
quantity: ["[[Mean square stability threshold of stochastic gradient descent]]"]
uses: ["[[Mean square stability threshold of stochastic gradient descent]]"]
about: ["[[Linear stability of minima under SGD]]"]
review: draft
---

Let $\theta^\star$ be an [[Interpolating minimum (definition)|interpolating minimum]] of the training objective with Hessian $H$ and per-example Hessians $H_i$, let $v_{\max}$ be a top eigenvector of $H$, and let [[Stochastic gradient descent (definition)|stochastic gradient descent]] use batches of $B$ distinct examples. Then the [[Mean square stability threshold of stochastic gradient descent|mean square stability threshold]] satisfies

$$\eta^\star_{\mathrm{var}} \le \frac{2\lambda_{\max}(H)}{\lambda_{\max}^2(H) + \frac{\rho}{n} \sum_{i=1}^{n} \left( v_{\max}^\top H_i v_{\max} - \lambda_{\max}(H) \right)^2}$$

and

$$\eta^\star_{\mathrm{var}} \le \frac{2 \operatorname{tr}(H)}{(1-\rho)\lVert H \rVert_{\mathrm{F}}^2 + \frac{\rho}{n} \sum_{i=1}^{n} \lVert H_i \rVert_{\mathrm{F}}^2}.$$

```quote
Let ${\boldsymbol{v}}_{\max}$ be a top eigenvector of ${\boldsymbol{H}}$. Then the step size $\eta^{*}_{\mathrm{var}}$ satisfies

$$\eta^{*}_{\mathrm{var}}\leq\frac{2\lambda_{\max}({\boldsymbol{H}})}{\lambda_{\max}^{2}({\boldsymbol{H}})+\frac{p}{n}\sum_{i=1}^{n}({\boldsymbol{v}}_{\max}^{\mathrm{T}}{\boldsymbol{H}}_{i}{\boldsymbol{v}}_{\max}-\lambda_{\max}({\boldsymbol{H}}))^{2}},$$

(17)

as well as

$${\eta^{*}_{\mathrm{var}}\leq\frac{2\mathrm{Tr}({\boldsymbol{H}})}{(1-p)\left\|{\boldsymbol{H}}\right\|_{\mathrm{F}}^{2}+\frac{p}{n}\sum_{i=1}^{n}\left\|{\boldsymbol{H}}_{i}\right\|_{\mathrm{F}}^{2}}}.$$

(18)
```

> [!notation]
> - $v_{\max}$ — a top eigenvector of the Hessian $H$ at the minimum.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.

## Proof

In the source, Appendix G. The threshold is $2/\lambda_{\max}(C^{+}D)$; the source evaluates the quadratic form of $C^{+}D$ at $v_{\max} \otimes v_{\max}$ for the first bound, and at the vectorization of the identity for the second, which bounds the largest eigenvalue from below and hence the threshold from above.

## Remarks

- The source writes the mixture weight as `p`, which is $\rho$ here. It writes the trace as `\mathrm{Tr}`, which the wiki writes $\operatorname{tr}$.
- Since the minimum is mean square stable only if $\eta \le \eta^\star_{\mathrm{var}}$, the first bound gives a necessary condition for stability at a learning rate $\eta$: a stable minimum satisfies
$$\lambda_{\max}(H) + \frac{\rho}{n\lambda_{\max}(H)} \sum_{i=1}^{n} \left( v_{\max}^\top H_i v_{\max} - \lambda_{\max}(H) \right)^2 \le \frac{2}{\eta}.$$
The left side is the sharpness plus a term in the variance of the per-sample curvature along the top direction. When all per-sample Hessians have the same curvature along $v_{\max}$ the variance is zero, the left side is the sharpness, and the condition reduces to $\lambda_{\max}(H) \le 2/\eta$, the threshold of [[Gradient descent (definition)|gradient descent]]. A larger variance makes the bound stricter.
- The source says the first bound is expected to be tight when one per-sample Hessian has a clear dominant direction, and the second when the per-sample Hessians have similar spectra in different bases. Neither is the threshold itself: both are necessary conditions for stability, and a minimum that meets them need not be stable.
- The bounds involve only the Hessian, its top eigenvector and the per-sample Hessians, not the matrix whose dimension is the square of the number of parameters that the threshold itself requires.