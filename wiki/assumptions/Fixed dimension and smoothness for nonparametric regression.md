---
type: assumption
summary: "The ambient dimension and smoothness are fixed, and the principal orbit dimension of every candidate subgroup is at most twice the smoothness."
axis: regime
source: "[[christie2024symmetry]]"
locator: "Assumption set (Q)"
review: draft
---

The dimension $d$ and the Hölder smoothness $\beta$ are fixed, and the sample size grows. Every closed connected subgroup $G$ considered has principal orbit dimension $\kappa_G$ satisfying the source's condition (Q2),
$$\kappa_G\le 2\beta.$$
The bandwidth of the base estimator is selected at the rate $h_n=an^{-1/(2\beta+d-\kappa_G)}$ for a positive constant $a$. Here $\kappa_G$ is the dimension of a principal orbit of $G$ on $\mathcal{X}$.

```quote
(Q2)

$d^{G}\leq 2\beta$.

Condition (Q1) says that the distribution $\mu$ is not “too concentrated” around any singularities of the action. This is satisfied in many normal situations, as shown in the example below. We also show that in some cases this is not satisfied. The second condition, (Q2), ensures that the new optimal bandwidth selection rule does not cause the variance of $f_{n}$ to increase too rapidly. When $d^{G}>2\beta$ the bound on the variance of the original estimator $f_{n}$ in (E2) can in fact increase with $n$. This is balanced by averaging over $O(h^{-d^{G}})$ more points, resulting in the overall reduction in variance. However, if $d^{G}>2\beta$ then we are saying that the number of points in each local ball $B(x,h)$ will decrease with $n$ rather than increase.
```

> [!notation]
> - $G$ — a closed connected subgroup of the ambient transformation group.
> - $\beta$ — the Hölder smoothness exponent.
> - $\kappa$ — the dimension of a principal orbit of a subgroup $G$; the source writes it `d^G`.
> - $h$ — the bandwidth of the base estimator; $h_n$ is its value at sample size $n$.
> - $a$ — a positive bandwidth constant.

## Remarks

- Condition (Q2) is part of the source's Assumption set (Q), together with (Q1) in [[Lipschitz group action and measure condition (Q1)]]. The source explains that when $\kappa_G>2\beta$ the variance bound can worsen (Section 3.2).
- The source writes the orbit dimension as a superscript d^G; this note writes $\kappa_G$ to avoid conflict with the differential symbol.
