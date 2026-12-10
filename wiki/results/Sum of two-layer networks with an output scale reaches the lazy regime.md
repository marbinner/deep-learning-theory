---
type: result
summary: "For a sum of two-layer networks with centered units, the expected inverse relative scale is bounded by a term vanishing with the width plus the reciprocal of the width times the output scale; any scaling with m alpha(m) diverging is lazy."
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2019lazy]]"
locator: "Section 1.2 and Appendix A.2"
assumes: ["[[Sum of two-layer networks with an output scale]]"]
uses: ["[[Inverse relative scale]]", "[[Two-layer network with an output scale]]"]
quantity: ["[[Inverse relative scale]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Consider a [[Two-layer network with an output scale|two-layer network with an output scale]] $h_m$ with $m$ units and output scale $\alpha(m)$, and initialize the unit parameters independently and identically distributed with $\mathbb{E}\,\varphi(\theta_i) = 0$ and $\mathrm{J}\varphi$ not identically zero on the support of the initialization, as in [[Sum of two-layer networks with an output scale]]. Then for large $m$,

$$\mathbb{E}\left[\kappa_{h_m}(\theta_0)\right] \lesssim m^{-1/2} + (m\,\alpha(m))^{-1} ,$$

where $\kappa_{h_m}$ is the [[Inverse relative scale]]. The source derives the bound from $\mathbb{E}\lVert h(w_{0})\rVert^{2}=m\,\alpha(m)^{2}\,\mathbb{E}\lVert\varphi(\theta)\rVert^{2}$ by independence and centering, the concentration of the differential, and the bound on the second differential (Appendix A.2). As long as $m\,\alpha(m) \to \infty$ as $m \to \infty$, both terms vanish and such models are bound to reach the lazy regime ([[Mean-field scaling]] is the critical scaling for which they do not).

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $\kappa_h$ — the inverse relative scale of the model $h$ at its initialization.
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.

```quote
When initializing with independent and identically distributed variables $(\theta_{i})_{i=1}^{m}$ satisfying $\mathbb{E}\phi(\theta_{i})=0$, and under the assumption that $D\phi$ is not identically $0$ on the support of the initialization, we prove in Appendix A.2 that for large $m$ it holds

$$\mathbb{E}[\kappa_{h_{m}}(w_{0})]\lesssim m^{-\frac{1}{2}}+(m\alpha(m))^{-1}.$$

As a consequence, as long as $m\alpha(m)\to\infty$ when $m\to\infty$, such models are bound to reach the lazy regime.
```

## Proof

In the source, Appendix A.2, "Justification for asymptotics": by independence and centering the squared norm of the initial output is $m\,\alpha(m)^2\,\mathbb{E}\lVert\varphi(\theta)\rVert^2$; by the law of large numbers the differential concentrates on $\mathbb{E}[\mathrm{J}\varphi(\theta)\,\mathrm{J}\varphi(\theta)^\top]$, whose norm is bounded away from zero because $\mathrm{J}\varphi$ is not identically zero on the support of the initialization; and the second differential is bounded by $\alpha(m)\,\mathrm{Lip}(\mathrm{J}\varphi)$. Substituting into the definition of $\kappa$ gives the bound.

## Remarks

- This is a statement about the expected value of the criterion at a random initialization, not about every initialization; the source presents it as explaining when such models "are bound to reach the lazy regime".
- The criterion is the one of [[Inverse relative scale]], which is sufficient for lazy training but not necessary ([[Lazy training]], Section 1.2): a model can be lazy even where the bound is large.
- The bound holds for every choice of the width-dependent scale such that $m\,\alpha(m) \to \infty$, for example $\alpha(m) = 1/\sqrt{m}$ or $\alpha(m) = m^{-1/4}$; [[Mean-field scaling]] is the scaling $\alpha(m) = 1/m$ for which the product stays at $1$ and the bound does not vanish.
- The source observes the transition in an experiment: on the teacher-student task of its Section 3.1, the scaling $1/\sqrt{m}$ leads to lazy training with a poor generalization as $m$ increases, while $1/m$ keeps the test error relatively close to $0$ for large $m$ (Section 3.1, Figure 2(a)).
