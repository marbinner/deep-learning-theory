---
type: result
summary: In a two-layer model with quadratic activations trained on features with mean zero and unit variance, the loss-minimizing capacity of each feature is a clipped affine function of its importance, with coefficients set by the input kurtosis.
rigor: proved
kind: proposition
provenance: published
source: "[[scherlis2022polysemanticity]]"
locator: "Section 3.4, Equation (15), and Appendix C"
models: ["[[Two-layer network]]"]
assumes: ["[[Independent features with unit variance]]"]
uses: ["[[Feature capacity]]"]
about: ["[[Superposition]]"]
review: draft
---

Consider the quadratic model trained on [[independent features with unit variance]]: the target is $y = \sum_{i=1}^{N} v_i x_i^2$, the model is $\hat y = \sum_{k=1}^{m} (E_{k,\cdot} \cdot x)^2 + a$, and both are scalars; the loss is the squared error. Write $C_i$ for the [[Feature capacity|capacity]] of feature $i$ and $\kappa$ for the kurtosis of a feature. For $\kappa > 3$, among allocations with $0 \le C_i \le 1$ and $\sum_i C_i = m$, the expected loss is minimized by

$$C_i = \max\left\{\min\left\{\frac{\kappa-1}{\kappa-3}\frac{v_i}{\mu} - \frac{2}{\kappa-3}, 1\right\}, 0\right\},$$

where $\mu$ is chosen so that $\sum_i C_i = m$. In that case feature $i$ is ignored when $(\kappa-1)v_i/2 < \mu$ and gets a full dimension when $v_i > \mu$; the source gives the band $\frac{2}{\kappa-1}\mu < v_i < \mu$, from equations (17) and (18), as the condition under which a feature is represented polysemantically, and states no converse. For $\kappa < 3$, every feature is either ignored or fully represented, and the $m$ features with the largest $v_i$ are represented; the source states this case for $\kappa \le 3$ and says nothing that separates $\kappa = 3$. Equation (15) has $\kappa - 3$ in a denominator, so it does not hold at that value. The source describes a critical point in its phase diagram, labelled C in Figure 4, where the marginal loss benefit curves are flat and equal in scale, so that any allocation with $\sum_i C_i = m$ is optimal and a feature may be ignored, represented monosemantically or represented polysemantically; it does not say at which kurtosis that critical point is.

> [!notation]
> - $v_i$ — the importance coefficient of feature $i$ in the quadratic target.
> - $\hat y$ — the scalar output of the quadratic model.
> - $a$ — the scalar bias of the quadratic model.
> - $\mu$ — the Lagrange multiplier for the total-capacity constraint.

```quote
### 3.4 Optimal capacity allocation

We now minimize the loss to find (Appendix C):

$\displaystyle C_{i}$
$\displaystyle=\max\left(\min\left(\frac{k-1}{k-3}\frac{v_{i}}{\lambda}-\frac{2}{k-3},1\right),0\right)$

(15)
[...]

Here $\lambda$ is a Lagrange multiplier determined by the condition that $\sum_{i}C_{i}=D$.
[...]

For kurtosis $k>3$, features will be ignored if

$\displaystyle\frac{k-1}{2}v_{i}<\lambda$

(17)

and fully represented if

$\displaystyle v_{i}>\lambda$

(18)

If $k\leq 3$, features will always either be ignored or fully represented because the loss is concave-down (or flat) in $C_{i}$.
[...]
```

## Proof

In the source, Section 3.4 and Appendix C. The expected loss is written in terms of the capacities and the squared embedding lengths; it is minimized first over the lengths and then over the capacities, with a Lagrange multiplier for $\sum_i C_i = m$. Appendix C checks that the resulting capacities and lengths are realized by some embedding matrix.

## Remarks

The source writes `D` for the embedding dimension, `k` for the kurtosis and `\lambda` for the Lagrange multiplier; this page writes $m$, $\kappa$ and $\mu$, because $\lambda$ is the ridge penalty in this wiki's notation. The derivation in Appendix A of the source assumes the features are IID with mean zero, unit variance and a finite fourth moment, and its step from the fourth-order moments to equation (34) keeps only the partitions of four terms that independence leaves nonzero; Section 3.2 states the same features with no further restriction on their distribution than mean zero and the identity covariance.
