---
type: definition
kind: quantity
summary: The order of the first non-vanishing derivative of an activation function at the origin, which sets the degree of the polynomial that approximates it near zero.
source: "[[zhou2021condensation]]"
locator: "Definition 1"
review: draft
---

Let $\varphi$ be the activation function of a hidden unit, smooth near the origin. Its **multiplicity** $\mu$ is the order of the first derivative at $0$ that does not vanish: $\varphi^{(s)}(0)=0$ for $s=1,2,\dots,\mu-1$ and $\varphi^{(\mu)}(0)\neq 0$. Equivalently, near $0$ the activation is approximated by a polynomial of degree $\mu$:

$$\varphi(x) \approx \frac{\varphi^{(\mu)}(0)}{\mu!}\,x^{\mu} .$$

The multiplicity is a property of the activation alone, not of the network or the data. When the first derivative at $0$ does not vanish, the multiplicity is $\mu=1$, as for $\tanh$, whose derivative at $0$ is $1$; a function that vanishes to order two at the origin, such as $x\tanh(x)$, has $\mu=2$.

```quote
Definition 1 (multiplicity $p$) .

Suppose that $\sigma(x)$ satisfies the following condition, there exists a $p\in\mathbb{N}^{*}$, such that the $s$-th order derivative $\sigma^{(s)}(0)=0$ for $s=1,2,\cdots,p-1$, and $\sigma^{(p)}(0)\neq 0$, then we say $\sigma$ has multiplicity $p$.
```

> [!notation]
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin.
> - $s$ — the order of a derivative of the activation, an index running from $1$ to $\mu$.

## Remarks

- The source writes the activation as `\sigma` and its multiplicity as `p`; this wiki writes the activation as $\varphi$ and the multiplicity as $\mu$ ([[Notation]]). The source's `p` is not the wiki's $p$, which is the number of trainable parameters.
- Common activations with $\mu=1$: $\tanh$, the logistic function and softplus (Remark 3.1 of [[zhou2021condensation]]); the introduction also lists GELU and Swish. $x\tanh(x)$ has $\mu=2$ and $x^2\tanh(x)$ has $\mu=3$. The rectified linear unit $\varphi(x)=\max(x,0)$ is not covered by Definition 1: it is not differentiable at $0$, so its multiplicity is not defined, and the source keeps "multiplicity $p=1$" and "ReLU-like" as separate classes (Section 5).
- The multiplicity is what ties the activation to condensation: the larger $\mu$, the higher the polynomial degree the activation can be approximated by near the origin, and the more orientations the weights can condense onto (see [[Maximal number of condensed orientations is twice the multiplicity of the activation]]).