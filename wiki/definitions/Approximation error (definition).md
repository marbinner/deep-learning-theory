---
type: definition
kind: quantity
summary: The distance between a target function and the function a network computes, measured in a norm over the input domain.
source: "[[yarotsky2017error]]"
locator: "Section 3"
review: draft
---

Let $f^\star$ be a target function on a domain $\mathcal{X}$ and let $\hat f$ be the function that a network computes. The **approximation error** of the network is the distance between the two functions in a norm over the domain. The sources on this page use two norms: the uniform error on the cube,

$$\lVert f^\star - \hat f \rVert_\infty = \max_{x \in [0,1]^d} \lvert f^\star(x) - \hat f(x) \rvert,$$

and the $L_2$ error under a probability distribution over the inputs, $\lVert f^\star - \hat f \rVert_{L_2}$, the square root of the expected squared difference. Which one a statement means is said in the statement.

> [!notation]
> - $\hat f$ — the function computed by the approximating network.

```quote
Given a function $f:[0,1]^{d}\to\mathbb{R}$ and its approximation $\widetilde{f}$, by the approximation error we will always mean the uniform maximum error $$\|f-\widetilde{f}\|_{\infty}=\max_{\mathbf{x}\in[0,1]^{d}}|f(\mathbf{x})-\widetilde{f}(\mathbf{x})|.$$
```

## Remarks

- The two norms give different rates in general: the uniform error bounds the $L_2$ error from above but not the other way round, and a bound in one is not a bound in the other.
- The error is a property of one target and one network, not of a class of targets. A statement about a class says that for every target in the class there is a network, or an architecture, that reaches the error.
- This page measures how far a network's function is from the target; it does not measure what training does. A small approximation error says that some setting of the weights is good, not that gradient descent finds it.
