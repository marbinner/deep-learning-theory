---
type: result
summary: Under symmetric product input laws, spherical online SGD learns every single-index target whose direction is not concentrated on few coordinates, at the Gaussian rate.
rigor: proved
kind: theorem
provenance: published
source: "[[young2026when]]"
locator: "Theorem 2"
assumes: ["[[Bounded independent input coordinates]]", "[[Symmetric input coordinates]]", "[[Smooth activation with bounded weighted derivatives]]", "[[Spherical online SGD]]", "[[Uniform initialization on the sphere]]", "[[Target direction with bounded fourth-moment norm]]", "[[Dimension tending to infinity]]"]
independent-of: [objective]
models: ["[[Single-index models]]"]
review: draft
---

Train a single neuron on a realizable single-index target by [[Spherical online SGD|spherical online SGD]] as in [[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]], with the input's coordinates independent, bounded, and **symmetric** in law, so that every third moment vanishes ([[Symmetric input coordinates]]). Then there is a constant $c_0$ that depends on the activation, on the bound on the coordinates and on the margin $\delta_\rho$, but not on the dimension, such that whenever the target direction satisfies

$$\lVert v_\star \rVert_4^4 \le c_0 ,$$

the conclusion of [[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]] holds for $v_\star$: the correlation with the target reaches $1 - \delta_\rho$ in $O(d)$ steps and the mean squared error to the target goes below any $\varepsilon$ in $O(d\log(1/\varepsilon))$ further steps, with probability $1 - O(d^{-A})$. No spread requirement on $v_\star$ is needed and no assumption on the first Hermite coefficient $c_1^\star$ of the link: its positivity is automatic under any product law with finite fourth moment.

```quote
Let Assumptions 1 and 2 hold with symmetric components ($\kappa_{3}^{(i)}=0$). There is $c_{0}(\sigma,K,\delta_{\rho})>0$ such that if $\|w^{*}\|_{4}^{4}\leq c_{0}$, the conclusion of Theorem 1 holds, with no $B$-spread requirement and no assumption on $c_{1}^{*}$.
```

> [!notation]
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $c_0$ — the threshold on the fourth-moment norm of the target direction: the bound below which the learning signal stays negative along the whole trajectory.
> - $c_1^\star$ — the generalized first Hermite coefficient of the link, $\mathbb{E}[v\,\varphi(v)]$ at a projection $v$.
> - $\kappa_{3}^{(i)}$ — the third moment of the $i$-th coordinate of the input, $\mathbb{E} x_i^3$; its vanishing says the coordinate law is symmetric.
> - $\delta_\rho$ — the fixed margin below correlation one, small enough for strong convexity near the target.
> - $\varepsilon$ — the tolerance on the mean squared error to the target.
> - $\rho$ — the correlation of the parameter with the target direction.
> - $A$ — the exponent of the probability $1 - O(d^{-A})$ the statement holds with: any fixed power of the dimension.
> - $C$ — the constant of the coordinate bound of [[Spherical online SGD stays incoherent under product input laws]] used along the trajectory.
> - $T$ — the number of steps of the run, $T = C_T\, d$ in the horizon of the delocalization bound.
> - $u$ — the projection of the input on the parameter, $u_t = w_t^\top x_t$.
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.
> - $\mathrm{polylog}$ — a quantity that grows no faster than a polynomial of the logarithm of its argument.

## Proof

The source proves it in Appendix E. For symmetric components the skewness term of the componentwise cancellation (the source's Lemma 2) vanishes, and each zero-bias difference in the error term of the signal starts at second order. Along the trajectory, [[Spherical online SGD stays incoherent under product input laws]] gives $\lvert w_{t,j} \rvert \le C(\lvert v_{\star,j} \rvert + \sqrt{\log(dT/\delta)/d})$ for every coordinate, and the error splits into a part off the support of $v_\star$, of order $\mathrm{polylog}/\sqrt{d}$, and a part on it, of order $\lVert v_\star \rVert_4^4 / \sqrt{1-\rho^2}$. The condition $\lVert v_\star \rVert_4^4 \le c_0$ keeps the total below half of the Gaussian signal, so the signal stays negative, and the two phases of [[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]] proceed as there.

## Remarks

- The condition is dimension-free: any target equidistributed over $k \ge 1/c_0$ coordinates qualifies, for a constant $k$ independent of $d$. A target concentrated on a vanishing number of coordinates can fail ([[A sparse target with a bump-concentrated activation expels spherical online SGD]]), so the $\ell_4$ condition cannot be dropped for the class of activations of the source's Assumption 2.
- For general, asymmetric product laws the same conclusion holds when the skewness on the support of the target is small: the source's Theorem 3 trades off the support size $k$, the largest third moment $\lvert\kappa_3^{(i)}\rvert$ on the support and the curvature of the activation, and keeps the learning signal negative when $\max_{i} \lvert \kappa_3^{(i)} \rvert$ times a curvature factor of the activation is at most $\delta_\rho\, m_\varphi / C_{\mathrm{sk}}$, where $m_\varphi$ bounds $\mathbb{E}[\varphi'(u)\varphi'(v)]$ below and $C_{\mathrm{sk}}$ is a constant of the analysis.
- The source's symbols are `\sigma`, `w^*` and `K`; this note writes $\varphi$, $v_\star$ and follows [[Bounded independent input coordinates]].