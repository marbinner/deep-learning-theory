---
type: result
summary: For a convex finite sum of smooth per-example losses that interpolate at a minimizer, the mean squared per-example gradient is at most twice a smoothness constant times the excess objective.
rigor: proved
kind: proposition
provenance: published
source: "[[vaswani2019fast]]"
locator: "Proposition 2"
assumes: ["[[Interpolation of the per-example losses]]", "[[Non-negative per-example losses]]", "[[Convex loss in the parameters]]", "[[Lipschitz gradient of the loss on every example]]", "[[Lipschitz gradient of the training objective]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
shows: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let the training objective be the finite average $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n}\ell_i(\theta)$. Suppose that every per-example loss $\ell_i$ is non-negative ([[Non-negative per-example losses]]), convex in the parameters ([[Convex loss in the parameters]]) and has a $\Lambda$-Lipschitz gradient ([[Lipschitz gradient of the loss on every example]]), that $\mathcal{L}$ has a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), and that [[Interpolation of the per-example losses|interpolation]] holds at a minimizer $\theta^\star$, so $\ell_i(\theta^\star) = 0$ for every $i$. Since each $\ell_i$ is non-negative and convex, $\theta^\star$ is a minimizer of every $\ell_i$, so $\nabla_\theta \ell_i(\theta^\star) = 0$ for every $i$. Then for every $\theta$,

$$\frac{1}{n}\sum_{i=1}^{n} \lVert \nabla_\theta \ell_i(\theta) \rVert^2 \le 2\Lambda\bigl(\mathcal{L}(\theta) - \mathcal{L}(\theta^\star)\bigr).$$

Equivalently, under uniform sampling of an example, this finite sum satisfies the weak growth condition with constant $\Lambda/U$. The source states the bound with $\Lambda$ the largest per-example smoothness constant; the constant here is a uniform bound on those constants.

```quote
#### Proposition 2 .

If the function $f(\cdot)$ is convex and has a finite-sum structure for a model that interpolates the data and $L_{\max}$ is the maximum smoothness constant amongst the functions $f_{i}(\cdot)$, then for all $w$,

$\displaystyle\mathbb{E}_{i}\left\|\nabla f_{i}(w)\right\|^{2}$
$\displaystyle\leq 2L_{max}\left[f(w)-f(w^{*})\right].$

(8)

Comparing the above equation to Equation 7, we see that any smooth finite-sum problem under interpolation satisfies the WGC with $\rho=\frac{L_{max}}{L}$. The WGC is thus satisfied by common loss functions such as the squared and squared-hinge loss. For these loss functions, if $L_{i}=L$ for all $i$, then Theorem 5 implies that SGD with $\eta=\frac{1}{L}$ results in linear convergence for strongly-convex functions. This matches the recently proved result of Ma et al. [22], whereas Theorem 6 allows us to generalize their result beyond strongly-convex functions.
```

## Proof

The source proves this in Appendix B.7. Smoothness and convexity of each $\ell_i$ give

$$\lVert \nabla_\theta \ell_i(\theta) \rVert^2 \le 2\Lambda\bigl(\ell_i(\theta) - \ell_i(\theta^\star)\bigr),$$

where $\Lambda$ is the per-example smoothness bound; non-negativity and interpolation give $\ell_i(\theta^\star) = 0$ and make $\theta^\star$ a minimizer of each $\ell_i$, hence $\nabla_\theta \ell_i(\theta^\star) = 0$. Averaging the bounds gives the stated inequality; comparing with the definition of the weak growth condition gives the constant $\Lambda/U$.

## Remarks

- The source writes the objective as `f`, its terms as `f_i`, the parameters as `w`, a minimizer as `w^*`, the largest per-example smoothness constant as `L_{\max}` and the objective smoothness constant as `L`; the wiki writes $\mathcal{L}$, $\ell_i$, $\theta$, $\theta^\star$, $\Lambda$ and $U$.
- The source's proof uses convexity and smoothness of each per-example loss, that $\theta^\star$ minimizes every loss (from non-negativity and interpolation), and that $\nabla_\theta \ell_i(\theta^\star) = 0$; the uniform smoothness bound $\Lambda$ of [[Lipschitz gradient of the loss on every example]] replaces the source's per-example constants.
- The bound is on the mean squared per-example gradient as a function of the excess objective; it is what turns interpolation into the weak growth condition used by the convergence results for convex and strongly convex objectives.
