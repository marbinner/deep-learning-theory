---
type: result
summary: "In simplified equations of a two-layer network with a fast second layer, the weights move, after the linear part is learned, close to a flow that holds the constant and the linear part of the output fixed."
rigor: proved
kind: proposition
provenance: published
source: "[[gerbelot2026singular]]"
locator: "Proposition 3.6, Section 3.2"
assumes: ["[[Two-layer network (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Positive Hermite coefficients of the activation and of a single-index link]]", "[[Second layer trained faster than first-layer weights on the sphere]]", "[[Infinitely wide two-layer network whose units start orthogonal to the target direction]]", "[[The pull of the higher Hermite components is dropped and the quadratic one is far from fitted]]", "[[Squared loss]]"]
uses: ["[[With a fast second layer a two-layer network learns the constant and then the linear part of a single-index target]]", "[[Population risk]]"]
about: ["[[Single-index models]]", "[[Mean-field limit]]"]
models: ["[[Two-layer network]]", "[[Single-index models]]"]
review: draft
---

Take the setting of [[With a fast second layer a two-layer network learns the constant and then the linear part of a single-index target]], with the equations of the network [[The pull of the higher Hermite components is dropped and the quadratic one is far from fitted|simplified to the drive of the quadratic part]]. Start at a time $t_0$ of order $\sqrt\varepsilon \log(1/\varepsilon)$ from weights as that theorem leaves them: output weights of order $\varepsilon^{-1/4}$, overlaps of order $\varepsilon^{1/4}$, and the constant and the linear part learned.

Rescale the output weights to $\varepsilon^{1/4} a$, the overlaps to $\varepsilon^{-1/4} s$, and the time after $t_0$ to $\tau = \varepsilon^{-1/4} (t - t_0)$. Then there is a second flow, in which the averages of the output weight and of its product with the overlap, $\langle a \rangle$ and $\langle a s \rangle$, are held constant by two multipliers, such that the distance of the two trajectories, over all units, is at most

$$\Bigl( C_0 \, \varepsilon^{1/4} \log \frac1\varepsilon + C \, \varepsilon^{1/8} \tau \Bigr) \mathrm{e}^{C_1 \tau}$$

for all $\tau$ up to a fixed horizon that does not depend on $\varepsilon$, or until the rescaled weights of one of the two reach a given size, whichever comes first. The constants $C$ and $C_1$ depend on that size, on the two functions and on the bound on the initial output weights.

So the network does not move as if only the quadratic part were present. The statement covers a stretch of time of order $\varepsilon^{1/4}$ after the linear part is learned. It does not say when the quadratic part is learned, or that it is.

```quote
Then there exist constants $C,K$ depending only on the problem data and $R$ such that, for any fixed time horizon $T$ independent of $\varepsilon$ [...] In particular, it shows that the effect of these coefficients cannot be ignored, and that, upon reaching the quadratic term, the dynamics (2.8)-(2.9) is not equivalent to the one obtained by keeping only the terms related to the coefficient $\varphi_{2}$.
```

> [!notation]
> - $t_0$ — the time at which the statement starts, after the linear part is learned.
> - $\tau$ — the time after $t_0$ in units of $\varepsilon^{1/4}$.
> - $C_0$, $C$, $C_1$ — constants that do not depend on $\varepsilon$.
> - $a$ — the output weight of a unit.

## Proof

In the source, Section 7 and Appendix B, from a general approximation of singularly perturbed flows near a set that integral constraints define.

## Remarks

- In the simulations of the source a small fraction of the units grows very large as the quadratic part is learned, while the others rearrange so that the learned parts are kept (Section 5). This is not part of the proposition.
- The auxiliary flow is not solved. The source calls its quantitative study challenging (Remark 3.8).
