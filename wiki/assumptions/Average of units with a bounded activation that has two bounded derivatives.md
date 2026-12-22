---
type: assumption
summary: "The network is the average of units that apply one activation to a linear function of the input. The activation and its first two derivatives are bounded, and only the weight vectors are trained."
axis: architecture
source: "[[arnaboldi2023highdimensional]]"
locator: "Eq. (1), Assumption A2 and the simplifying assumptions, Section 2"
models: ["[[Two-layer network]]"]
review: draft
---

The network with $m$ units is

$$f(x; \theta) = \frac1m \sum_{j=1}^{m} \varphi(w_j^\top x),$$

and training moves the weight vectors $w_j \in \mathbb{R}^d$ only. The activation $\varphi$ is twice differentiable, and $\varphi$, $\varphi'$ and $\varphi''$ are bounded.

```quote
The student activation function $\sigma$ is twice differentiable, with $\lVert\sigma^{(i)}\rVert_{\infty}\leq K$ for $i=0,1,2$.
```

## Remarks

- The error function meets the condition. The ReLU does not, and the square does not either. The source argues that the square may be used all the same as long as the weights stay bounded, because a bounded function agrees with it there.
- [[Average of smooth units of a linear function with no output weights]] is a neighbouring condition with other bounds on the derivatives.
