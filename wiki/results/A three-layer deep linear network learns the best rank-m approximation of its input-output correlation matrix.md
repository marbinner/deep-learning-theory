---
type: result
summary: The stable fixed points of a three-layer deep linear network are the best rank-m approximation of the input-output correlation matrix, and every other fixed point is a saddle.
rigor: proved
kind: theorem
provenance: published
source: "[[saxe2013exact]]"
locator: "Section 1.2 and Eq. (7)"
assumes: ["[[Whitened inputs]]"]
uses: ["[[Deep linear network (definition)]]", "[[Input-output correlation matrix]]", "[[Connectivity mode]]", "[[Gradient flow on a three-layer linear network decouples into one system per singular mode]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] with $L = 2$ have [[whitened inputs]], hidden width $m$ with $m < \min(c,d)$, and [[input-output correlation matrix]] $C = \sum_{\alpha=1}^{r} s_\alpha u_\alpha v_\alpha^\top$ of rank $r$. Then a fixed point of the gradient flow of [[Gradient flow on a three-layer linear network decouples into one system per singular mode]] represents at most $m$ of the $r$ modes, with

$$a^\alpha \cdot \beta^\alpha = s_\alpha \quad \text{and} \quad a^\alpha \cdot \beta^\gamma = 0 \ \text{for } \gamma \neq \alpha$$

for those modes, and $a^\alpha = \beta^\alpha = 0$ for the rest. When $m \le r$ there are $\binom{r}{m}$ families of such fixed points, and all of them are unstable except the one in which the $m$ strongest modes are active. Hence every globally stable fixed point satisfies

$$W^{(2)} W^{(1)} = \sum_{\alpha=1}^{m} s_\alpha u_\alpha v_\alpha^\top ,$$

which is the closest rank-$m$ matrix to $C$, and, as the source states citing an earlier analysis of linear networks, the dynamics has only saddle points and no non-global local minima: every other critical point is a saddle.

```quote
The fixed point structure of gradient descent learning in linear networks was worked out in [19]. [...] In the language of the connectivity modes, a necessary condition for a fixed point is $a^{\alpha}\cdot b^{\beta}=s_{\alpha}\delta_{\alpha\beta}$, [...] To satisfy these relations for undercomplete hidden layers ($N_{2}<N_{1},N_{2}<N_{3}$), $a^{\alpha}$ and $b^{\alpha}$ can be nonzero for at most $N_{2}$ values of $\alpha$. [...] However, all of these fixed points are unstable, except for the one in which only the first $N_{2}$ strongest modes, i.e. $a^{\alpha}$ and $b^{\alpha}$ for $\alpha=1,\ldots,N_{2}$ are active. [...] In terms of the original synaptic variables ${W^{21}}$ and ${W^{32}}$, all globally stable fixed points satisfy $${W^{32}}{W^{21}}=\textstyle\sum_{\alpha=1}^{N_{2}}s_{\alpha}u_{\alpha}v_{\alpha}^{T}.$$ [...] Hence when learning has converged, the network will represent the closest rank $N_{2}$ approximation to the true input-output correlation matrix.
```

## Proof

In the source, Section 1.2. It reads the fixed point condition off the mode equations, counts the families by choosing which $m$ of the $r$ modes are active, and shows that the fixed points with a weaker mode active are unstable. The source attributes the fixed point structure, the count of families and their instability to an earlier analysis of linear networks, which it cites as reference [19]; of its own, the source states Eq. (7) and that the network then represents the closest rank-$m$ approximation.

## Remarks

- The learned map is the truncation of $C$ to its $m$ largest singular values, so the network keeps the strongest input-output associations and discards the rest. What it learns therefore depends on the data through the singular values and on the width through the truncation, not on the initialization, as long as the dynamics reaches a stable fixed point.
- The statement is for an undercomplete hidden layer, $m < \min(c,d)$. An overcomplete linear network can represent $C$ exactly, and then the global minimum has zero loss.
- The result is about the fixed points and their stability. It does not by itself give a rate of convergence; that is the subject of [[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]].
