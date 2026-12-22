---
type: result
summary: "In an infinitely wide two-layer network whose second layer is faster by a large factor, the constant part of a single-index target is learned first and its linear part second, at explicit times that shrink with that factor."
rigor: proved
kind: theorem
provenance: published
source: "[[gerbelot2026singular]]"
locator: "Propositions 3.1 and 3.2, and Theorem 3.3"
assumes: ["[[Two-layer network (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Positive Hermite coefficients of the activation and of a single-index link]]", "[[Second layer trained faster than first-layer weights on the sphere]]", "[[Infinitely wide two-layer network whose units start orthogonal to the target direction]]", "[[Squared loss]]"]
uses: ["[[Population risk]]"]
about: ["[[Single-index models]]", "[[Mean-field limit]]"]
models: ["[[Two-layer network]]", "[[Single-index models]]"]
review: draft
---

Train a [[Two-layer network (definition)|two-layer network]] without biases on [[Isotropic Gaussian covariates|isotropic Gaussian inputs]] and [[Positive Hermite coefficients of the activation and of a single-index link|labels]] $y = q(\xi^\top x)$, by gradient flow on half the population squared error, with [[Second layer trained faster than first-layer weights on the sphere|a second layer that is faster by the factor]] $1/\varepsilon$. The [[Infinitely wide two-layer network whose units start orthogonal to the target direction|width and the dimension are infinite, and all units start orthogonal to]] $\xi$. Write $\langle \cdot \rangle$ for the average over the units, so that the network has the constant component $c_0 \langle a \rangle$ and the linear component $c_1 \langle a s \rangle$, to be compared with $q_0$ and $q_1$ of the target. For $\varepsilon$ small enough:

- **Constant part.** For every $\kappa \in (0,1)$, $\langle a \rangle$ is within $\varepsilon^{\kappa} + C \varepsilon \log(1/\varepsilon)$ of $q_0 / c_0$ at some time no later than
$$\frac{\varepsilon}{c_0^2} \max\Bigl( 0, \; \kappa \log \frac1\varepsilon + \log \Bigl| \langle a \rangle_{t=0} - \frac{q_0}{c_0} \Bigr| \Bigr) .$$
- **Linear part.** For every $\delta \in (0,1)$ and $c > 0$, the fraction $1 - \delta$ of the linear component is learned no later than
$$\Bigl( \frac{1}{4 c_1 q_1} + c \Bigr) \sqrt{\varepsilon} \, \log \frac1\varepsilon ,$$
and the fraction $1 - \varepsilon^{1/4}$ no later than $C_1 \sqrt{\varepsilon} \log(1/\varepsilon)$.

The constants $C$ and $C_1$ depend on the two functions and on the initial output weights. Theorem 3.3 of the source approximates the whole trajectory by explicit functions up to any fixed multiple of the time $\sqrt{\varepsilon} \log(1/\varepsilon)$. Nothing is said about later times, at which the components of degree two and more would be learned.

```quote
For any constant $c_{1}>0$, $\alpha\in(0,1)$ and $\varepsilon$ sufficiently small, [...] Our first main result shows that the timescale on which the constant component (the coefficient $\varphi_{0}$) is learned to a precision close to $\varepsilon$ is of order $\frac{\varepsilon\log(\frac{1}{\varepsilon})}{\sigma_{0}^{2}}$. [...] The second part shows that, on a longer timescale of order $\mathcal{O}(\sqrt{\varepsilon}\log(\frac{1}{\varepsilon}))$, the coefficient is learned up to a precision of $\varepsilon^{1/4}$.
```

> [!notation]
> - $\kappa$ — the exponent of the precision for the constant part.
> - $\delta$ — the fraction of the linear part that is not yet learned.
> - $c$ — any positive constant.
> - $C$, $C_1$ — constants that do not depend on $\varepsilon$.
> - $a$ — the output weight of a unit.

## Proof

In the source, Section 7. The constant part alone obeys a linear equation in the time $t/\varepsilon$. The linear part obeys an equation in which the output weights and the overlaps drive each other, so both grow exponentially at a rate of order $1/\sqrt\varepsilon$ from their start. The theorem bounds the distance of the full equations from these two.

## Remarks

- The times are upper bounds as stated in the two propositions. The source says that its theorem recovers the times of the earlier prediction by Berthier, Montanari and Zhou down to the constants (Remark 3.5).
- The steps here do not come from a small initialization. They come from the ratio of the two speeds and from the overlaps that start at zero.
- The limits of width and dimension are taken before $\varepsilon \to 0$. By the source, the bounds that are known justify them on these time scales only if both grow exponentially with $1/\varepsilon$ (Section 4).
