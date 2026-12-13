---
type: result
summary: For the one-coordinate target on Rademacher inputs there is a smooth strictly increasing activation whose geodesic signal is positive on a band of correlations, expelling spherical online SGD.
rigor: proved
kind: proposition
provenance: published
source: "[[young2026when]]"
locator: "Proposition 2"
assumes: ["[[Activation with a bump-concentrated derivative]]", "[[Spherical online SGD]]", "[[One-coordinate target direction]]", "[[Rademacher input coordinates]]", "[[Dimension tending to infinity]]"]
independent-of: [initialization, objective]
models: ["[[Single-index models]]"]
review: draft
---

Let the input be Rademacher, the target the one-coordinate target $v_\star = e$ (a direction on the first coordinate), and the activation the bump-concentrated $\varphi(t) = 0.005\,t + \Phi\bigl(\tfrac{t-1.25}{0.05}\bigr)$ of [[Activation with a bump-concentrated derivative]]: smooth, strictly increasing, with $c_1^\star = 0.005 > 0$. Then the **geodesic signal** $\mathcal{S}_{\mathrm{geo}}$ — the limit of the learning signal taken when the iterate is delocalized away from the target: the parameter $w = \rho v_\star + \sqrt{1-\rho^2}\, w_\perp$ with $w_\perp$ spread, whose projection on the direction orthogonal to $v_\star$ in the plane of $w$ and $v_\star$ becomes a standard normal $g$ in the limit, independent of the Rademacher projection $v = v_\star^\top x$ — satisfies

$$\mathcal{S}_{\mathrm{geo}}(\rho) > 0 \quad \text{for all } \rho \in [0.30,\, 0.76],$$

with $\mathcal{S}_{\mathrm{geo}}(0.64) = +0.0078$; and for learning rate $\eta = c/d$ with $c$ small enough, [[Spherical online SGD|online SGD]] from any start with $\rho_0 \in [1/3,\, 0.7]$ whose off-support component is incoherent is **expelled**: with probability $1 - \delta - \exp(-\Omega(d))$, $\rho_t \le 0.76$ for all $t \le C_T d$, and $\rho_t \le 0.4$ from step $O(d)$ on. The failure concerns the normalized update and the Gaussian rate: since $\varphi' \ge 0.005$, unconstrained SGD still learns this target under any isotropic law, but with constants far from the Gaussian ones.

```quote
Let $x$ be Rademacher, $w^{*}=e_{1}$, and $\sigma(t)=0.005\,t+\Phi\bigl(\tfrac{t-1.25}{0.05}\bigr)$. Then $\sigma$ satisfies Assumption 2 with $\sigma^{\prime}>0$ and $c_{1}^{*}=0.005>0$. Nevertheless, (i) $\mathcal{S}_{\rm geo}(\rho)>0$ for all $\rho\in[0.30,\,0.76]$, with $\mathcal{S}_{\rm geo}(0.64)=+0.0078$, and (ii) for $\eta=c/d$ with $c\leq c_{0}$ and $d\geq d_{0}\,\mathrm{polylog}(d/\delta)$, online SGD from any $w_{0}$ with $\rho_{0}\in[1/3,\,0.7]$ whose component off the support of $w^{*}$ is incoherent is expelled. With probability $1-\delta-e^{-\Omega(d)}$, $\rho_{t}\leq 0.76$ for all $t\leq C_{T}d$, and $\rho_{t}\leq 0.4$ from step $O(d)$ on.
```

> [!notation]
> - $e$ — the one-coordinate target: the direction of the target on the first coordinate, $v_\star = e_1$ in this note's notation.
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $\Phi$ — the standard normal distribution function.
> - $c_1^\star$ — the generalized first Hermite coefficient of the link, $\mathbb{E}[v\,\varphi(v)]$ at a projection $v$.
> - $\mathcal{S}_{\mathrm{geo}}$ — the geodesic signal: the limit of the learning signal taken when the iterate is delocalized away from the target, the CLT turning the projection on the direction orthogonal to $v_\star$ in the plane of $w$ and $v_\star$ into a standard normal; it is $\sqrt{1-\rho^2}$ times the derivative of the geodesic loss in the correlation.
> - $\rho$ — the correlation of the parameter with the target direction: $\rho_t$ at step $t$ and $\rho_0$ at initialization.
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.
> - $u$ — the projection of the input on the parameter in the geodesic limit, $u = \rho v + \sqrt{1-\rho^2}\, g$ with $g$ the Gaussian variable of the limit.
> - $g$ — the standard normal random variable the projection of the parameter on the direction orthogonal to $v_\star$ in the plane of $w$ and $v_\star$ converges to under the CLT; independent of $v$.
> - $c$ — the constant in the learning rate $\eta = c/d$.
> - $C_T$ — the constant with which the number of steps grows with the dimension; $T = C_T\, d$ the number of steps of the run.
> - $\delta$ — the probability of the event the bound fails on.

## Proof

The source proves it in Appendix F. Part (i) is a one-dimensional Gaussian integral of an explicit function: interval arithmetic certifies the sign on the whole band and the value at $\rho = 0.64$ to within $10^{-16}$. Part (ii) applies the trajectory argument of [[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]] with the drift reversed: delocalization holds for any target, a conditional central limit theorem reduces the signal to the profile of part (i), and the certified band acts as a barrier for the drift.

## Remarks

- The construction needs $\varphi'$ concentrated in a bump, which [[Convexity restores the signal on the one-coordinate target under Rademacher inputs]] shows is impossible for a convex activation: every nondecreasing convex activation, ReLU included, keeps the signal negative on the whole band and restores learnability at the Gaussian rate. The source's search over random convex activations on two sparse-target families found no sign reversal, and the standard activations (tanh, logistic, erf, GELU, SiLU, softplus, ReLU and their rescalings) do not reverse the signal either.
- The first Hermite coefficient of the construction is positive but tiny: both atoms of the Rademacher projection sit on the flat part of $\varphi$, so $c_1^\star$ is small though positivity is automatic ([[Symmetric product laws learn every target whose direction is not concentrated on few coordinates]], Lemma 5 of the source). No positivity condition alone can replace target incoherence.
- For a delocalized target the same construction fails: the projection is then approximately Gaussian, its mass spreads over the bump, and the signal returns to the Gaussian curve.
- The source's symbols are `\sigma`, `w^*` and `e_1`; this note writes $\varphi$, $v_\star$ and $e$.