---
type: result
summary: In the quadratic model with independent features, the source gives a band of importances for polysemantic representation, empty when the input kurtosis is at most three.
rigor: proved
kind: proposition
provenance: published
source: "[[scherlis2022polysemanticity]]"
locator: "Section 3.5.1"
assumes: ["[[Independent features with unit variance]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm]
uses: ["[[Feature capacity]]", "[[Optimal capacity allocation in a quadratic model]]"]
about: ["[[Polysemanticity]]"]
review: draft
---

Consider the [[Optimal capacity allocation in a quadratic model|quadratic model]] trained on [[independent features with unit variance]], with kurtosis $\kappa$ and Lagrange multiplier $\mu$ fixed by $\sum_i C_i = m$. The source gives a band of importances on which a feature $i$ with capacity $0 < C_i < 1$ is represented polysemantically: its importance $v_i$ lies strictly between $\frac{2}{\kappa-1}\mu$ and $\mu$ (equations 17 and 18, which the source states as a sufficient condition, "Features will be polysemantic if"). For $\kappa \le 3$ the source shows from the concavity of the loss in $C_i$ that every feature is either ignored or fully represented, and that the features represented are the $m$ most important ones. Polysemanticity of the allocation therefore requires kurtosis above three, which the source associates with sparse features.

```quote
Features will be polysemantic if (equations 17 and 18)
$$v_{i}<\lambda<\frac{k-1}{2}v_{i}$$
or equivalently
$$\frac{2}{k-1}\lambda<v_{i}<\lambda$$
Note that for $k<3$, this is impossible, so features will never be partially represented (polysemantic).
```

> [!notation]
> - $v_i$ — the importance coefficient of feature $i$ in the quadratic target.

## Proof

In the source, Section 3.5.1: the band follows from the clipped allocation (15), which gives an intermediate capacity $0 < C_i < 1$ exactly where the two bounds hold. The source states the band as a sufficient condition; it states no converse.

## Remarks

The source writes `k` for the kurtosis and `\lambda` for the multiplier; this page writes $\kappa$ and $\mu$. The statement is about the capacity allocation that minimizes the expected loss of the quadratic model, not about what gradient descent finds in a trained network; the empirical phase diagrams of Sections 3.5 to 3.7 of the source compare the prediction with quadratic, ReLU and GeLU models. The band is sufficient, not necessary: at the critical point of the phase diagram (Section 3.6) the marginal loss curves are flat and equal, any allocation that makes full use of the dimensions is optimal, and a feature may be represented polysemantically there with the band empty; the source's Conclusions state the condition as the equality and significance of the marginal loss reductions, a different condition from the band.