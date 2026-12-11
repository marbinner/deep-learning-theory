---
type: definition
kind: object
family: activation
formula: "\\log(1 + \\exp(x))"
smooth: yes
monotone: yes
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
summary: "The smooth activation that is the logarithm of one plus the exponential, the primitive of the logistic sigmoid."
axis: architecture
source: "[[barron2021squareplus]]"
locator: "Eq. (2)"
review: draft
---

**The softplus** is the activation function

$$\varphi(x) = \log\left(1 + \exp(x)\right),$$

the primitive of the [[Logistic sigmoid|logistic sigmoid]]. It is smooth and increasing, positive everywhere, and it is an upper bound on the rectifier $\max(x, 0)$ that approaches the rectifier as $|x|$ grows; unlike the rectifier, it is infinitely differentiable.

```quote
If smooth or non-zero gradients are desired, a softplus [...] is often used in place of ReLU: $$\operatorname{softplus}(x)=\log(\exp(x)+1)$$ (2) Softplus is an upper bound on ReLU that approaches ReLU when $|x|$ is large but, unlike ReLU, is $C^{\infty}$ continuous.
```

## Remarks

- The source writes the function as `softplus`; this page writes the activation as $\varphi$ of an input $x$.
- Its derivative is the logistic sigmoid, and its second derivative is the density of a logistic distribution, as the source notes.
- The function is not bounded: it tends to zero as the input goes to minus infinity, and it grows without bound as the input grows. It is not a polynomial, and scaling its input does not scale its output by the same factor.
