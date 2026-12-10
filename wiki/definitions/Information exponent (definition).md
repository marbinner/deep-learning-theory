---
type: definition
kind: quantity
summary: The degree of the first non-zero derivative of the population loss, as a function of the correlation with the truth, at the equator of the sphere.
source: "[[benarous2021online]]"
locator: "Definition 1.2"
review: draft
---

Let a rank-one estimation problem be given by a unit vector $\theta^\star \in \mathbb{R}^d$ and a population loss $\Phi$ that depends on the parameter $\theta$ only through the correlation $s(\theta) = \theta^\top \theta^\star$, so that $\Phi(\theta) = \psi(s(\theta))$ for a function $\psi : [-1, 1] \to \mathbb{R}$. The **information exponent** of the problem is the integer $\kappa \ge 1$ such that $\psi$ is $\kappa + 1$ times differentiable, $\psi^{(\ell)}(0) = 0$ for every $1 \le \ell < \kappa$, $\psi^{(\kappa)}(0) < 0$, and $\psi^{(\kappa+1)}$ is bounded on $[-1, 1]$.

```quote
In this paper, we show that a key quantity governing the performance of online SGD is the following, which we call the information exponent for a population loss. [...] We say a population loss $\Phi_{N}$ has information exponent $k$ if $\phi\in C^{k+1}([-1,1])$ and there exist $C,c>0$ such that

$$\begin{cases}\frac{d^{\ell}\phi}{dm^{\ell}}(0)=0&1\leq\ell<k\\
\frac{d^{k}\phi}{dm^{k}}(0)\leq-c<0\\
\lvert\lvert\frac{d^{k+1}\phi}{dm^{k+1}}(m)\rvert\rvert_{\infty}\leq C\end{cases}\,.$$
```

> [!notation]
> - $\kappa$ — the information exponent.
> - $\Phi$ — the population loss.
> - $\psi$ — the population loss as a function of the correlation.
> - $s$ — the correlation of the parameter with the truth, $s(\theta) = \theta^\top \theta^\star$.

## Remarks

- The information exponent is the degree of the first non-zero term in the Taylor expansion of the population loss about the equator $s = 0$. The source requires the first non-zero derivative to be negative, because otherwise the population gradient points away from the truth and no estimator that follows it can be consistent (the remark after Definition 1.2).
- For a single-index target on standard Gaussian inputs trained with the squared loss, the information exponent is the degree of the first non-zero Hermite coefficient of the link function; see [[The information exponent of a single-index target is its first non-zero Hermite degree]].
- The source writes the dimension `N`, the parameter `θ_N`, the correlation `m_N(x)`, the population loss `Φ_N`, the function of the correlation `φ`, and the exponent `k`; this note writes $d$, $\theta^\star$, $s$, $\Phi$, $\psi$ and $\kappa$, because $\theta$ is the wiki's parameter, $\varphi$ is the wiki's activation, $m$ is the width and $k$ is an index.
