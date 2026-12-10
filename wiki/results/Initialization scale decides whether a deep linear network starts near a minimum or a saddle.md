---
type: result
summary: For a deep linear network with Gaussian parameters whose variance is a negative power of the width, the initialization is close to a global minimum when the exponent is below one and close to a saddle when it is above.
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2022saddle]]"
locator: "Theorem 1"
assumes: ["[[Deep linear network (definition)]]", "[[Convex cost on the matrix computed by the network]]", "[[Gaussian initialization whose variance scales as a power of the width]]"]
independent-of: [data, target, algorithm]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[Deep linear network (definition)|deep linear network]] of depth $L$ and width $w$ have parameters drawn from a [[Gaussian initialization whose variance scales as a power of the width|Gaussian initialization whose variance is $w^{-\gamma}$]], with $\gamma \ge 1 - 1/L$, and let $C$ be a [[Convex cost on the matrix computed by the network|convex cost]] whose set of minimizers is non-empty, has Lebesgue measure zero and does not contain the zero matrix.

Then, as $w \to \infty$, the Euclidean distances from the initialization to the nearest global minimum and to the nearest saddle are of stochastic order:

- for $1 - 1/L \le \gamma < 1$, the distance to the nearest global minimum is of order $w^{-(1-\gamma)(L-1)/2}$ and the distance to the nearest saddle is of order $w^{(1-\gamma)/2}$;
- for $\gamma = 1$, both distances are of order one;
- for $\gamma > 1$, the distance to the nearest global minimum is of order one and the distance to the nearest saddle is of order $w^{-(\gamma-1)/2}$.

```quote
Suppose that the set of matrices that minimize $C$ is non-empty, has Lebesgue measure zero, and does not contain the zero matrix. Let $\theta$ be i.i.d. centered Gaussian r.v. of variance $\sigma^{2}=w^{-\gamma}$ where $1-\frac{1}{L}\leq\gamma<\infty$. Then: 1. if $1-\frac{1}{L}\leq\gamma<1$, we have $d_{\mathrm{m}}\asymp w^{-\frac{(1-\gamma)(L-1)}{2}}$ and $d_{\mathrm{s}}\asymp w^{\frac{1-\gamma}{2}}$, 2. if $\gamma=1$, we have $d_{\mathrm{m}},d_{\mathrm{s}}\asymp 1$, 3. if $\gamma>1$ we have $d_{\mathrm{m}}\asymp 1$ and $d_{\mathrm{s}}\asymp w^{-\frac{\gamma-1}{2}}$.
```

## Proof

In the source, Appendix B: the distance to the nearest critical point is computed from the smallest and largest singular values of the product of the weight matrices at a Gaussian initialization.

## Remarks

- "Of stochastic order" is the source's $\asymp$: the ratio of the distance to the given power of the width is bounded away from zero and infinity in probability as the width grows.
- The source writes the two distances as `d_{\mathrm{m}}` and `d_{\mathrm{s}}`, and the variance as `\sigma^{2}`.
- The three cases are the three regimes of training: the neural tangent kernel regime below one, the mean-field regime at one, and the saddle-to-saddle regime above one. The theorem is about the distance to critical points, not about the dynamics; the dynamics of the case above one is the subject of [[Gradient flow escapes the origin of a deep linear network along a rank-one path]] and of [[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]].
