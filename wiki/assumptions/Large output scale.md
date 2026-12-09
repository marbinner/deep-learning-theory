---
type: assumption
aliases: [Lazy scaling, Large initialization scale]
summary: The output of the model enters the objective multiplied by a scale that the results take to be large.
axis: initialization
source: "[[chizat2019lazy]]"
locator: "Section 1.2"
review: draft
---

The output of the model enters the objective multiplied by a scale $\alpha$, and the results that cite this condition take $\alpha$ large. For a homogeneous network, scaling the initialization by a factor changes the dynamics in the same way as scaling the output by the corresponding power of that factor, so the two ways of writing the condition are equivalent there.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.

```quote
Considering a scaling factor $\alpha>0$, it holds

$$\kappa_{\alpha h}(w_{0})=\frac{1}{\alpha}\|\alpha h(w_{0})-y^{\star}\|\frac{\|D^{2}h(w_{0})\|}{\|Dh(w_{0})\|^{2}}.$$

Thus, $\kappa_{\alpha h}(w_{0})$ simply decreases as $\alpha^{-1}$ when $\alpha$ grows and $\|\alpha h(w_{0})-y^{\star}\|$ is bounded, leading to lazy training for large $\alpha$
```

## Remarks

- The scale can equally be written on the initialization: [[woodworth2020kernel]] scale the parameters by $\alpha$ at initialization and study the limits $\alpha \to \infty$ and $\alpha \to 0$, and the source notes that for homogeneous models the dynamics obtained by scaling the initialization are equivalent to those obtained by scaling the output (Section 3).
- The source's criterion for laziness is that a quantity built from the model's output and its differential at the initialization be much less than one (Eq. (1)); the scale condition is what makes that quantity small when the initial output is close to zero. A model with a large initial output is not made lazy by a large $\alpha$ alone, because the distance to the target then grows with $\alpha$.
- For a homogeneous model whose initial output has bounded norm, the criterion decreases like $\alpha^{-1}$, so every large $\alpha$ is lazy; the limit $\alpha \to 0$ is the other end of the spectrum, where the tangent kernel changes during training ([[woodworth2020kernel]], Section 3).