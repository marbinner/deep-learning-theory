---
type: assumption
summary: The activation is such that a two-layer network of its units approximates every Lipschitz function of one variable with a number of units of order the interval length times the Lipschitz constant over the accuracy.
axis: architecture
source: "[[eldan2016power]]"
locator: "Assumption 1"
review: draft
---

An activation $\varphi$ is **universal** when there is a constant $\kappa \ge 1$ such that the following holds. For every $\Lambda$-Lipschitz function $g : \mathbb{R} \to \mathbb{R}$ that is constant outside an interval $[-a,a]$, and every accuracy $\delta > 0$, there are weights $u_j$, slopes $v_j$ and offsets $\gamma_j$ such that

$$\sup_{z \in \mathbb{R}} \Bigl\lvert g(z) - \sum_{j=1}^{m} u_j\, \varphi(v_j z + \gamma_j) \Bigr\rvert \le \delta \qquad \text{with} \qquad m \le \kappa\,\frac{a\Lambda}{\delta} .$$

```quote
Given the activation function $\sigma$, there is a constant $c_{\sigma}\geq 1$ (depending only on $\sigma$) such that the following holds: For any $L$-Lipschitz function $f:\mathbb{R}\rightarrow\mathbb{R}$ which is constant outside a bounded interval $[-R,R]$, and for any $\delta$, there exist scalars $a,\{\alpha_{i},\beta_{i},\gamma_{i}\}_{i=1}^{w}$, where $w\leq c_{\sigma}\frac{RL}{\delta}$, such that the function

$$h(x)=a+\sum_{i=1}^{w}\alpha_{i}\cdot\sigma(\beta_{i}x-\gamma_{i})$$

satisfies

$$\sup_{x\in\mathbb{R}}\left|f(x)-h(x)\right|\leq\delta.$$
```

> [!notation]
> - $\kappa$ — the constant of the assumption, which depends only on the activation.
> - $\Lambda$ — the Lipschitz constant of the one-dimensional function that is approximated.
> - $a$ — the radius of the interval outside which the one-dimensional function is constant.
> - $\delta$ — the accuracy of the approximation.
> - $u_j$ — the output weight of unit $j$ of the one-dimensional network.
> - $v_j$ — the slope of unit $j$ of the one-dimensional network.
> - $\gamma_j$ — the offset of unit $j$ of the one-dimensional network.
> - $z$ — a real number.
> - $g$ — the one-dimensional function that the assumption approximates.

## Remarks

- The source writes `\sigma` for the activation, `c_{\sigma}` for $\kappa$, `L` for $\Lambda$, `R` for $a$, and `w` for the number of units. It adds a constant term $a$ to the sum, which a unit with zero slope reproduces and which the form above leaves out.
- The source proves the assumption for the ReLU in its Appendix A, and derives it for sigmoidal activations, including the threshold, from a theorem of Debao. Its Section 1 notes that the bound on the number of units may be weakened to any polynomial in $a$, $\Lambda$ and $1/\delta$, at the cost of a worse polynomial dependence on the dimension in its main theorem.
- The assumption is what makes a three-layer network able to compute a univariate function of a computed quantity, and through that a radial function: the first two layers approximate the squared norm coordinate by coordinate, and the third applies the univariate function to it.
