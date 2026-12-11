---
type: assumption
summary: The depth of the network class grows as a power of the sample size, chosen to balance the approximation error against the estimation error of the empirical minimizer.
axis: regime
source: "[[lin2023optimal]]"
locator: "Theorem 3.1 and its proof"
review: draft
---

The depth $L$ of the network class is chosen as a power of the sample size $m$:

$$L \sim m^{\frac{d}{4r+2d}},$$

where $d$ is the input dimension and $r$ the smoothness index of the target class; the source's Theorem 3.1 writes the choice with the letter $L$ on both sides, which is a typo for $m$, as the proof's balance of the two error terms shows. The choice is part of the estimator: the class of deep convolutional networks with zero padding and max pooling, of depth $L$ and filter size $s$, is fixed once $L$ is chosen, and $L$ grows with the sample. The power is the one that balances the approximation error of Theorem 2.1 against the estimation error of the empirical minimizer.

```quote
Let $r,c_{0}>0$, $s\geq 2$, $M>0$ and $0<\delta<1$. If $|y_{i}|\leq M$, $f_{\rho}\in Lip^{(r,c_{0})}$ and $L\sim L^{\frac{d}{4r+2d}},$ then with confidence $1-\delta$ there holds

$$\mathcal{E}(\pi_{M}f_{D,L,s}^{pool})-\mathcal{E}(f_{\rho})\leq C_{3}m^{-\frac{2r}{2r+d}}(\log m)^{\max\left\{\frac{2r}{d},2\right\}},$$

where $C_{3}$ is a constant depending only on $r,c_{0},s,d$ and $M$.
```

> [!notation]
> - $r$ — the smoothness index of the target class, the number of bounded derivatives plus the Hölder exponent.
> - $s$ — the filter size of the convolutional layers, an integer with $s \ge 2$.
> - $\delta$ — the confidence level: the bound holds with confidence $1-\delta$.
> - $C_3$ — the constant of the excess-risk bound, depending only on $r$, $c_0$, $s$, $d$ and $M$.
> - $M$ — the bound on the labels $|y_i| \le M$, and the truncation level of the classes.
> - $c_0$ — the constant of the Hölder condition on the derivatives of order $r$: the source writes the smoothness as $r = s + \mu$ with the Hölder exponent $\mu$; this wiki writes the index $r$ and keeps the constant $c_0$.
> - $\mu$ — the Hölder exponent of the derivatives of order $s$ of the source's smooth class, with $0 < \mu \le 1$.

## Remarks

- The condition is on how the hypothesis class grows with the data, not on the data or the target: it is the regime in which the source's learning theorem is stated, and the power is the one that balances the two error terms of the proof.
- The source's Theorem 3.1 writes the choice as $L\sim L^{d/(4r+2d)}$; the proof's balance of the approximation error $L^{-4r/d}\log^{4r/d} L$ against the estimation error $L^{2}\log L \log m / m$ gives $L \sim m^{d/(4r+2d)}$, which is what this note states. The typo is noted in [[Empirical risk minimization over a zero-padded convolutional network with max pooling reaches the minimax rate of a Holder class up to logarithmic factors]].
- The bound holds with confidence $1-\delta$ for every sample size $m$; no lower bound on $m$ is stated, and the constants hide the dependence on $r$, $d$, $s$ and $M$.
- The same growth of the class with the data appears in [[Depth and weight bound grow as powers of the sample size]] for the constrained class of [[yang2024rates]], where the weight bound grows as well.