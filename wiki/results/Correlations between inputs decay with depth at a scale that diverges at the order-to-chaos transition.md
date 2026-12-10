---
type: result
summary: In a wide fully connected network at initialization, the correlation of two inputs approaches its fixed point over a depth scale that diverges at the order-to-chaos transition.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 3, eqs. (8) and (9)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]"]
independent-of: [data, target, objective, algorithm]
shows: ["[[Order-to-chaos transition]]"]
quantity: ["[[Correlation depth scale]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let a fully connected network have $L$ layers with the [[Gaussian initialization of a fully connected network|Gaussian initialization]] of its weights and biases, and let every hidden width be large ([[Wide hidden layers]]). Then the [[Correlation of two inputs after l layers|correlation]] $c^{(l)}$ of two inputs approaches its fixed point $c^\star$ exponentially with depth, at the [[Correlation depth scale|correlation depth scale]] $\xi_c$:

$$|c^{(l)} - c^\star| \sim \mathrm{e}^{-l/\xi_c} \quad \text{for large } l .$$

In the ordered phase $c^\star = 1$ and $\xi_c^{-1} = -\log \chi_1$, so $\xi_c$ diverges as $\chi_1$ approaches one from below. The scale is therefore arbitrarily long at the [[Order-to-chaos transition|order-to-chaos transition]], and finite on both sides of it: in the ordered phase the correlation of any two inputs reaches one, and in the chaotic phase it reaches a value below one, at a finite depth scale.

```quote
In the ordered phase $c^{*}=1$ and so $\xi_{c}^{-1}=-\log\chi_{1}$. Since the transition between order and chaos occurs when $\chi_{1}=1$ it follows that $\xi_{c}$ diverges at any order-to-chaos transition so long as $q^{*}$ and $c^{*}$ exist.
```

## Derivation

The source expands the correlation map about its fixed point to first order in the distance from it (Appendix 7.2), which gives eq. (8) with the coefficient of eq. (9); the logarithm of that coefficient is minus the inverse depth scale. As for the length, the expansion is carried out inside the mean-field approximation, which replaces each layer's preactivations by a Gaussian with the same first two moments, and the source takes that approximation as given (Section 2).

## Remarks

- The claim that $\xi_c$ diverges at any order-to-chaos transition is stated for every activation and every pair of variances for which the fixed points of the squared length and of the correlation exist; it is not restricted to the hyperbolic tangent.
- [[poole2016exponential]] report that correlations typically take about twenty layers to approach their fixed point, while the squared length needs only four (their Section 3); [[schoenholz2017deep]] measure the two depth scales and find the length scale consistently shorter than the correlation scale (their Section 3).
- In the ordered phase the correlation reaches one, so the two inputs become more alike as they propagate, which the source describes as their converging to each other; the scale is long there because the approach is slow, not because the two inputs stay distinguishable.
