---
type: assumption
summary: The width is a polynomial in the sample size and the inverse of the smallest eigenvalue, times a factor exponential in the depth.
axis: regime
source: "[[du2019gradient]]"
locator: "Theorem 5.1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The width $m$ of a fully connected network with $L-1$ hidden layers is finite and grows with the depth as a factor $2^{O(L)}$ times a polynomial in the number of training samples, in the inverse of the smallest eigenvalue of the kernel matrix and in the inverse of the failure probability. It is the dependence that a result under this condition states.

```quote
Assume for all $i\in[n]$, $\left\|\mathbf{x}_{i}\right\|_{2}=1$, $\left|y_{i}\right|=O(1)$ and the number of hidden nodes per layer

$\displaystyle m=\Omega\left(2^{O(H)}\max\left\{\frac{n^{4}}{\lambda_{\min}^{4}\left(\mathbf{K}^{(H)}\right)},\frac{n}{\delta},\frac{n^{2}\log(\frac{Hn}{\delta})}{\lambda_{\min}^{2}\left(\mathbf{K}^{(H)}\right)}\right\}\right)$

where $\mathbf{K}^{(H)}$ is defined in Equation (7).
```

## Remarks

- [[Polynomially wide network]] is the corresponding condition when the width is polynomial in the depth as well, as for a residual network.
- The source counts the depth as $H$, the number of hidden layers; here it is $L$, counting the output layer, so the factor $2^{O(H)}$ is $2^{O(L)}$.
- The exponential is a property of the analysis of the fully connected architecture, not of the number of layers alone: the source obtains a polynomial dependence for a residual network (Section 4).
