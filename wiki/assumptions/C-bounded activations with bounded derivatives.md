---
type: assumption
summary: Every activation of the network is twice continuously differentiable, and its value, its first derivative and its second derivative are all bounded by a constant multiple of its L2 norm under the standard normal.
axis: architecture
source: "[[daniely2016toward]]"
locator: "Definition 6"
review: draft
---

Every activation $\varphi$ of the network is twice continuously differentiable, and its value, its first derivative and its second derivative are all bounded in absolute value by $\lVert \varphi \rVert\, C$, where $\lVert \varphi \rVert$ is the $L_2$ norm of the activation under the standard normal, $\lVert \varphi \rVert^2 = \mathbb{E}_{X \sim \mathcal{N}(0, 1)}\, \varphi(X)^2$, and $C$ is a constant.

```quote
An activation $\sigma:{\mathbb{R}}\to{\mathbb{R}}$ is $C$-bounded if it is twice continuously differentiable and $\|\sigma\|_{\infty},\|\sigma^{\prime}\|_{\infty},\|\sigma^{\prime\prime}\|_{\infty}\leq\|\sigma\|C$.
```

> [!notation]
> - $C$ — the constant of [[daniely2016toward]] that bounds the activation and its first two derivatives by $\lVert \varphi \rVert\, C$, where $\lVert \varphi \rVert$ is the $L_2$ norm of the activation under the standard normal.

## Remarks

- The condition rules out the rectified linear unit, whose second derivative is a measure and not a bounded function; [[daniely2017sgd]] proves separate results for ReLU activations, in which the bound on the replication depends on the depth through the depth-optimal replication and the composition depth of the skeleton.
- The source lists the popular sigmoid-like activations as satisfying it: the logistic function, the error function, $x/\sqrt{1+x^2}$, $\tanh$ and $\tan^{-1}$.
- The two papers use the same name for two different constants: in [[daniely2016toward]] $C$ is a multiple of the $L_2$ norm of the activation under the standard normal, while in [[daniely2017sgd]] it is the bound itself, the three norms bounded by $C$, and it is the $C$ that enters the bound on the replication and the complexity of the skeleton of that paper.
- [[Bounded activation]] is the weaker condition that bounds only the value of the activation; it does not require differentiability.