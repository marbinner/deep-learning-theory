---
type: result
summary: A single-index target whose direction is spread across coordinates is learned by spherical online SGD at the Gaussian rate, in near-linearly many steps and samples, under any product law with independent bounded coordinates.
rigor: proved
kind: theorem
provenance: published
source: "[[young2026when]]"
locator: "Theorem 1"
assumes: ["[[Bounded independent input coordinates]]", "[[Smooth activation with bounded weighted derivatives]]", "[[Spherical online SGD]]", "[[Uniform initialization on the sphere]]", "[[Spread target direction]]", "[[Dimension tending to infinity]]"]
independent-of: [objective]
models: ["[[Single-index models]]"]
review: draft
---

Train a single neuron on a realizable single-index target $y_t = \varphi(v_\star^\top x_t)$ by [[Spherical online SGD|spherical online SGD]] with learning rate $\eta = c/d$, from a uniform start ([[Uniform initialization on the sphere]]), where the input has independent, mean-zero, unit-variance, bounded coordinates ([[Bounded independent input coordinates]]) and the activation is smooth with bounded weighted derivatives and strictly increasing ([[Smooth activation with bounded weighted derivatives]]). Let the target direction $v_\star$ be **spread** ([[Spread target direction]]): $\sqrt d\, \lVert v_\star \rVert_\infty \le B_{\mathrm{spread}}$ for a constant that does not grow with $d$. Then for any $A > 0$ and any dimension large enough, with probability $1 - O(d^{-A})$ over the initialization and the first $T_1 = O(d\,\alpha_{\min}^{-1})$ samples, SGD reaches correlation $\rho_t \ge 1 - \delta_\rho$ with the target within $T_1$ steps, and conditionally on this, after $T = O(d\,\alpha_{\min}^{-1} + \kappa\, d \log(1/\varepsilon))$ steps,

$$\mathbb{E}\, \lVert w_T - v_\star \rVert^2 \le \varepsilon ,$$

over the remaining samples. Here $\alpha_{\min}$ is the smallest Gaussian signal on the range of correlations from $-1/2$ to $1 - \delta_\rho$, bounded below through the uniform positivity of $\mathbb{E}[\varphi'(u)\varphi'(v)]$ for monotone activations, and $\kappa$ is a condition number of the strongly convex phase. Each step consumes one fresh sample, so $n = O(d\,\mathrm{polylog}(d/\varepsilon))$ samples suffice: within polylogarithmic factors of the information-theoretic $\Theta(d)$, matching the Gaussian rate of [[benarous2021online]], without batch reuse. The source states this sample bound for any product distribution with more than four moments ([[young2026when]], Contributions), and proves Theorem 1 here under the bounded coordinates of [[Bounded independent input coordinates]]; its Propositions H.2 and H.3 give the sub-Gaussian and heavy-tailed forms, listed in the Remarks.

```quote
Let Assumptions 1 and 2 hold, let $w^{*}$ be $B$-spread, and fix $A>0$. For $d\geq d_{0}(\sigma,K,B,A)\,\mathrm{polylog}(d/\varepsilon)$, run projected SGD with $\eta=c/d$ from uniform $w_{0}$ for $T=O\bigl(d\,\alpha_{\min}^{-1}+\kappa\,d\log(1/\varepsilon)\bigr)$ steps. With probability $1-O(d^{-A})$ over the initialization and the first $T_{1}=O(d\,\alpha_{\min}^{-1})$ samples, SGD reaches $\rho_{t}\geq 1-\delta_{\rho}$ within $T_{1}$ steps, and conditionally on this, $\mathbb{E}\|w_{T}-w^{*}\|^{2}\leq\varepsilon$ over the remaining samples.
```

> [!notation]
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $\rho$ — the correlation of the parameter with the target direction: $\rho_t = w_t^\top v_\star$ at step $t$, and $\rho_0$ at initialization.
> - $\alpha_{\min}$ — the smallest Gaussian signal on the range of correlations the escape phase runs over: the drift of the correlation at its slowest.
> - $\kappa$ — the condition number of the strongly convex phase near the target.
> - $\delta_\rho$ — the fixed margin below correlation one, small enough for strong convexity near the target.
> - $\varepsilon$ — the tolerance on the mean squared error to the target.
> - $c$ — the constant in the learning rate $\eta = c/d$.
> - $T$ — the number of steps of the run; $C_T$ the constant with which it grows with the dimension.
> - $A$ — the exponent of the probability $1 - O(d^{-A})$ the statement holds with: any fixed power of the dimension.
> - $u$ — the projection of the input on the parameter, $u_t = w_t^\top x_t$.
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.
> - $\mathcal{S}$ — the learning signal of a pair of directions: the expectation of $(\varphi(u)-\varphi(v))\,\varphi'(u)$ against the component of the input orthogonal to the span of the two directions, the drift of the correlation up to a factor.
> - $\mathrm{polylog}$ — a quantity that grows no faster than a polynomial of the logarithm of its argument.

## Proof

The source proves it in Appendix D, in the two phases the Gaussian analysis has. The projected update gives the correlation a drift of $-\eta\sqrt{1-\rho_t^2}\,\mathcal{S}(w_t, v_\star)$ plus a second-order correction of $O(c^2 \eta)$, where $\mathcal{S}$ is the learning signal. In the escape phase, [[Spherical online SGD stays incoherent under product input laws]] keeps the iterate in the class where the signal of a delocalized pair is the Gaussian one up to a weighted Lindeberg bound (the source's Lemma 3), the bound holds uniformly over the whole trajectory, and Bernstein's inequality for conditionally sub-exponential martingale increments concentrates the correlation around its drift. In the final phase, local strong convexity at $v_\star$ and the strong-growth property of the tangential gradient give geometric convergence at constant step size.

## Remarks

- No condition on the first Hermite coefficient $c_1^\star = \mathbb{E}[v\,\varphi(v)]$ of the link appears: the source proves it is automatically positive under any product law with finite fourth moment (its Lemma 5), though its magnitude matters, since the activation of [[A sparse target with a bump-concentrated activation expels spherical online SGD]] has $c_1^\star > 0$ vanishingly small yet fails for a sparse target.
- The spread requirement can be dropped for symmetric input laws ([[Symmetric input coordinates]]) and traded against the skewness of the law ([[Symmetric product laws learn every target whose direction is not concentrated on few coordinates]]).
- The source extends the theorem to sub-Gaussian coordinates and to heavy-tailed coordinates with moments of order $p > 4$, at the cost of additional polylogarithmic factors (Propositions H.2 and H.3); Gaussian inputs are covered, the product-law statements containing the Gaussian baseline as a special case.
- The result is for information exponent one: the flow time $\eta T = O(1)$ that the escape needs is what exponent one requires, and higher exponents need delocalization over longer horizons, which the source's Grönwall bound no longer gives at the conjectured rate (Section 9).