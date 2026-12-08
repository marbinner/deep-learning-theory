---
type: result
summary: In a two-layer model with quadratic activations and independent features, the loss-minimizing capacity of each feature is a clipped affine function of its importance, with coefficients set by the input kurtosis.
rigor: proved
kind: proposition
provenance: published
source: "[[scherlis2022polysemanticity]]"
locator: "Section 3.4, Equation (15), and Appendix C"
assumes: ["[[Independent features with unit variance]]"]
uses: ["[[Feature capacity]]"]
about: ["[[Superposition]]"]
review: draft
---

Consider the quadratic model trained on [[independent features with unit variance]]: the target is $y = \sum_{i=1}^{N} v_i x_i^2$, the model is $\hat y = \sum_{k=1}^{m} (E_{k,\cdot} \cdot x)^2 + a$, and both are scalars; the loss is the squared error. Write $C_i$ for the [[Feature capacity|capacity]] of feature $i$ and $\kappa$ for the kurtosis of a feature. For $\kappa > 3$, among allocations with $0 \le C_i \le 1$ and $\sum_i C_i = m$, the expected loss is minimized by

$$C_i = \max\left\{\min\left\{\frac{\kappa-1}{\kappa-3}\frac{v_i}{\mu} - \frac{2}{\kappa-3}, 1\right\}, 0\right\},$$

where $\mu$ is chosen so that $\sum_i C_i = m$. In that case feature $i$ is ignored when $(\kappa-1)v_i/2 < \mu$, gets a full dimension when $v_i > \mu$, and is represented polysemantically when neither holds. For $\kappa \le 3$, every feature is either ignored or fully represented, and the $m$ features with the largest $v_i$ are represented.

> [!notation]
> - $v_i$ — the importance coefficient of feature $i$ in the quadratic target.
> - $\hat y$ — the scalar output of the quadratic model.
> - $a$ — the scalar bias of the quadratic model.
> - $\mu$ — the Lagrange multiplier for the total-capacity constraint.

## Proof

In the source, Section 3.4 and Appendix C. The expected loss is written in terms of the capacities and the squared embedding lengths; it is minimized first over the lengths and then over the capacities, with a Lagrange multiplier for $\sum_i C_i = m$. Appendix C checks that the resulting capacities and lengths are realized by some embedding matrix.

## Remarks

The source writes `D` for the embedding dimension, `k` for the kurtosis and `\lambda` for the Lagrange multiplier; this page writes $m$, $\kappa$ and $\mu$, because $\lambda$ is the ridge penalty in this wiki's notation. The derivation assumes only the first two moments and the fourth moment of the features, not a particular distribution.
