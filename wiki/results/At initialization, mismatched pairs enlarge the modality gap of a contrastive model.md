---
type: result
kind: theorem
summary: At random initialization with embeddings drawn uniformly from the sphere, the modality gap of a contrastive model grows at the start of training, and the growth increases with the initial inverse temperature.
rigor: proved
provenance: published
source: "[[yaras2026explaining]]"
locator: "Theorem 3.3"
assumes: ["[[Parallel embeddings of the two modalities]]", "[[The embeddings are uniform on the sphere at initialization]]"]
about: ["[[Learning from noisy pairs]]"]
review: draft
---

Consider the same contrastive setup as in [[The modality gap of a contrastive model with learnable temperature closes at most as fast as one over the log squared]], with the rows of the two embedding matrices drawn independently and uniformly from the unit sphere $\mathbb{S}^{d-1}$ at initialization. Then with probability $1-\delta$ the time derivative of the modality gap at $t = 0$ satisfies

$$\left.\frac{\mathrm{d}\Delta}{\mathrm{d}t}\right|_{t=0} \;\geq\; 4\beta_0\gamma_0\left(\frac{\xi_1 - 2\mathrm{e}^{a}\varepsilon}{\xi_2 + (\mathrm{e}^{a}-\mathrm{e}^{-a})\varepsilon} - 2\varepsilon\right),$$

with $a = \beta_0(1-\gamma_0^2)$, $\varepsilon = \sqrt{\log((4n+1)/\delta)/(2n)}$ and $\xi_1, \xi_2$ explicit in the modified Bessel functions of the first kind (Theorem 3.3). The source establishes positivity in the large-$n$ limit: as $n \to \infty$ the bound becomes $4\beta_0\gamma_0\,\xi_1/\xi_2$ almost surely (Equation 9), and a recurrence of the modified Bessel functions shows $\xi_1/\xi_2 > 0$ for every dimension $d$, so the gap grows at initialization. In the special case $d = 3$, and for $\gamma_0 = \Theta(1)$, the growth is of order $\beta_0$, so a large initial inverse temperature encourages a large increase.

> [!notation]
> - $\Delta$ — the modality gap: the distance between the centers of the two modalities.
> - $\beta_0$ — the initial inverse temperature.
> - $\gamma_0$ — the initial gap parameter: the offset of the parallel-embedding constraint at initialization.
> - $a$ — the product $\beta_0(1-\gamma_0^2)$.
> - $\varepsilon$ — the concentration term $\sqrt{\log((4n+1)/\delta)/(2n)}$. The source writes it `\epsilon`.
> - $\xi_1$, $\xi_2$ — the explicit constants of the bound, in the modified Bessel functions of the first kind.
> - $\delta$ — the confidence parameter of the probability $1-\delta$.

```quote
Theorem 3.3. Suppose the rows of ${\bm{H}}_{X}(0),{\bm{H}}_{Y}(0)$ are drawn independently and uniformly from $\mathbb{S}^{d-1}$ and let $a=\beta_{0}(1-\gamma_{0}^{2})$. Then with probability $1-\delta$, we have [...] (8)
```

## Proof

The source proves Theorem 3.3 in Appendix B.4, by concentration of the inner products of uniform vectors on the sphere and an explicit evaluation of the bound in the large-$n$ limit.

## Remarks

- The theorem is a statement at initialization: it says that the modality gap grows at $t=0$, which the source attributes to the large amount of mismatched pairs caused by random initialization (Section 3.2).
- The bound depends on the objective through its initial inverse temperature $\beta_0$ and initial gap parameter $\gamma_0$, both properties of the contrastive loss at initialization, so the result is not independent of the objective; the growth increases with $\beta_0$, which is large in practice, and the source verifies it in experiments with randomly initialized CLIP models (Section 3.2, Figure 4(b)).
- Like the previous theorem, this is not about the fraction of mismatched pairs: it is a statement at initialization, where the fraction is not a parameter of the setup.