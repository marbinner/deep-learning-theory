---
type: result
aliases: ["Empirical risk minimization over a zero-padded convolutional network with max pooling reaches the minimax rate of a Holder class up to logarithmic factors"]
summary: Empirical risk minimization over a zero-padded convolutional network with max pooling reaches the minimax rate of a smooth target class up to logarithmic factors, under bounded labels and i.i.d. samples.
rigor: proved
kind: theorem
provenance: published
source: "[[lin2023optimal]]"
locator: "Theorem 3.1 and Corollary 3.2"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[Squared loss]]", "[[Training set drawn independently from the data distribution]]", "[[Rectified linear activation]]", "[[The depth of the network class grows as a power of the sample size]]"]
independent-of: [initialization, algorithm]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $r > 0$ be the smoothness index, $c_0 > 0$ the Hölder constant, $s \ge 2$ the filter size, $M > 0$ the bound on the labels, and $0 < \delta < 1$. Under $|y_i| \le M$, a regression function in the smooth class and [[Training set drawn independently from the data distribution|i.i.d.]] samples, [[Empirical risk minimization|empirical risk minimization]] over the truncated class of deep convolutional networks with zero padding and max pooling, with the depth chosen of order $m^{d/(4r+2d)}$, reaches excess risk

$$C_3 m^{-2r/(2r+d)} (\log m)^{\max\{2r/d,\, 2\}}$$

with confidence $1-\delta$, where $C_3$ depends only on $r$, $c_0$, $s$, $d$ and $M$. The classical minimax lower bound says no algorithm does essentially better than $m^{-2r/(2r+d)}$ on the class, so the rate is minimax up to logarithmic factors (Corollary 3.2).

```quote
Let $r,c_{0}>0$, $s\geq 2$, $M>0$ and $0<\delta<1$. If $|y_{i}|\leq M$, $f_{\rho}\in Lip^{(r,c_{0})}$ and $L\sim L^{\frac{d}{4r+2d}},$ then with confidence $1-\delta$ there holds

$$\mathcal{E}(\pi_{M}f_{D,L,s}^{pool})-\mathcal{E}(f_{\rho})\leq C_{3}m^{-\frac{2r}{2r+d}}(\log m)^{\max\left\{\frac{2r}{d},2\right\}},$$

where $C_{3}$ is a constant depending only on $r,c_{0},s,d$ and $M$.
```

> [!notation]
> - $c_0$ — the constant of the Hölder condition on the derivatives of order $r$ of the source's smooth class.
> - $C_3$ — the constant of the excess-risk bound, depending only on $r$, $c_0$, $s$, $d$ and $M$.
> - $\mathcal{E}$ — the source's generalization error: the squared loss integrated over the data distribution.
> - $\delta$ — the confidence level: the bound holds with confidence $1-\delta$.
> - $\mu$ — the Hölder exponent of the derivatives of order $s$ of the source's smooth class.
> - $s$ — the filter size of the convolutional layers, an integer with $s \ge 2$.
> - $M$ — the bound on the labels $|y_i| \le M$, and the truncation level of the classes.

## Proof

In the source, Section 3. The upper bound combines the approximation rate of Theorem 2.1 with a uniform convergence bound over the network class, whose complexity is controlled by its $O(L)$ free parameters; the depth is chosen to balance the two. The lower bound is the classical minimax lower bound for the smooth class, which the source cites from its reference [20].

## Remarks

- The source writes the regression function with the letter `f` and the subscript rho, and the sample size with the letter `m`; this note names them in prose because both letters carry other meanings in this wiki's notation.
- The source's Theorem 3.1 writes the depth choice as $L\sim L^{d/(4r+2d)}$, which is a typo for $m^{d/(4r+2d)}$: the depth is chosen as a power of the sample size, and the statement above reads it so.
- The bound is on the excess risk of the truncated empirical minimizer: the truncation at level $M$ keeps the estimator bounded, and it does not increase the error because the regression function is bounded by $M$ too. The source writes the minimizer with the subscript for the sample.
- The rate is minimax up to the factor $(\log m)^{\max\{2r/d, 2\}}$: the source says no learning algorithm based on the sample does essentially better than $m^{-2r/(2r+d)}$ on the class, citing the classical theory.
- The theorem is about least squares empirical risk minimization over the fixed architecture; it says nothing about training algorithms finding the weights, and the architecture has no fully connected layers, which the source names as the novelty over earlier work on hybrid structures.
- The approximation counterpart is [[A zero-padded convolutional network with max pooling approximates a Holder target at a rate in depth squared over log depth]].