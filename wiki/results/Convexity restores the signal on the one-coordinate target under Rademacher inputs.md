---
type: result
summary: On Rademacher inputs with the one-coordinate target, every nondecreasing convex activation with finite slope keeps the geodesic signal negative, ReLU included, and restores learnability.
rigor: proved
kind: theorem
provenance: published
source: "[[young2026when]]"
locator: "Theorem 4"
assumes: ["[[Spherical online SGD]]", "[[Smooth activation with bounded weighted derivatives]]", "[[Rademacher input coordinates]]", "[[One-coordinate target direction]]", "[[Uniform initialization on the sphere]]", "[[Dimension tending to infinity]]"]
independent-of: [objective]
models: ["[[Single-index models]]"]
review: draft
---

Let the input be Rademacher, the target the one-coordinate target $v_\star = e$, and the activation $\varphi$ nondecreasing and convex, with finite upper slope and $\varphi(1) > \varphi(-1)$. Then the **geodesic signal** $\mathcal{S}_{\mathrm{geo}}$ satisfies

$$\mathcal{S}_{\mathrm{geo}}(\rho) \le -a^2 \sqrt{1-\rho^2} \qquad \text{and} \qquad \mathcal{S}_{\mathrm{geo}}(\rho) < 0 \quad \text{for every } \rho \in [0, 1),$$

where $a = \inf \varphi' \ge 0$ is the lower slope. This includes ReLU. If $\varphi$ also satisfies the smoothness and decay of [[Smooth activation with bounded weighted derivatives]], [[Spherical online SGD|online SGD]] learns $v_\star$ at the rate of the source's Theorem 1: the two-phase escape from the uninformative region near $\rho = 0$ in $O(d)$ steps plus a descent to error $\varepsilon$ in $O(d\log(1/\varepsilon))$ steps. That rate is the Gaussian rate of [[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]], which the source states for spread targets under general product laws; here it comes from the proof of Theorem 4, run on the one-coordinate target with the drift reversed (Appendix G), not from the spread condition.

```quote
Let $x$ be Rademacher, $w^{*}=e_{1}$, and let $\sigma$ be nondecreasing and convex with $\sup\sigma^{\prime}<\infty$ and $\sigma(1)>\sigma(-1)$. Then, with $a:=\inf\sigma^{\prime}\geq 0$, we have $\mathcal{S}_{\rm geo}(\rho)\leq-a^{2}\sqrt{1-\rho^{2}}$ and $\mathcal{S}_{\rm geo}(\rho)<0$ for every $\rho\in[0,1)$. This includes ReLU. If $\sigma$ also satisfies Assumption 2, online SGD learns $w^{*}$ at the rate of Theorem 1.
```

> [!notation]
> - $e$ — the one-coordinate target: the direction of the target on the first coordinate, $v_\star = e_1$ in this note's notation.
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $\mathcal{S}_{\mathrm{geo}}$ — the geodesic signal: the limit of the learning signal when the component of the parameter off the support of the target is spread.
> - $\rho$ — the correlation of the parameter with the target direction.
> - $a$ — the lower slope of the activation, $\inf \varphi'$.

## Proof

The source proves it in Appendix G. Integration by parts turns the signal into a quadratic form in the increments of $\varphi$ against an explicit weight; the counterexamples of [[A sparse target with a bump-concentrated activation expels spherical online SGD]] concentrate the increments of $\varphi$ where this weight is positive, which convexity forbids. Writing $\varphi$ as a mixture of ramps reduces the claim to the negativity of an explicit kernel, which follows from a trapezoid inequality for the standard normal density and a truncated-mean inequality. Learnability follows as in part (ii) of that proposition with the drift reversed.

## Remarks

- Together with [[A sparse target with a bump-concentrated activation expels spherical online SGD]], this settles the simplest sparse case, a one-coordinate target with Rademacher inputs: the failure of the Gaussian rate needs an activation whose derivative is concentrated in a bump, and convexity alone guarantees learning. The signal claim holds for every correlation in $[0,1)$ and every start with an incoherent off-support component; the learnability clause runs from the uniform start of [[Uniform initialization on the sphere]], as the source's Theorem 1 does, and the paper states no learnability from an arbitrary initialization.
- The source's Conjecture 1 asks whether, for symmetric product laws and strictly monotone convex activations, the geodesic signal is negative on $[0,1)$ for every target and sparse targets are learnable at the Gaussian rate; extending Theorem 4 to other sparse targets and to general symmetric laws would close it (Remark G.2 of the source).
- The source's symbols are `\sigma`, `w^*` and `e_1`; this note writes $\varphi$, $v_\star$ and $e$.