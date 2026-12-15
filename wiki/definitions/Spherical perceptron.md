---
type: definition
kind: object
axis: architecture
models: ["[[Perceptron]]"]
summary: "A perceptron whose weight vector is constrained to the sphere of radius the square root of the input dimension."
source: "[[malatesta2023high]]"
locator: "Section 1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **spherical perceptron** is a [[Perceptron (definition)|perceptron]] whose weight vector $w \in \mathbb{R}^{d}$ is constrained to the sphere of radius $\sqrt{d}$,

$$\sum_{i=1}^{d} w_{i}^{2} = w^\top w = d ,$$

so that its output on an input $x$ is $\operatorname{sign}(w^\top x)$. The constraint fixes the scale of the weight vector, which leaves its direction as the only free choice.

```quote
If instead the weights lie on the $N-$dimensional sphere of radius $\sqrt{N}$, i.e. $\sum_{i=1}^{N}w_{i}^{2}=\boldsymbol{w}\cdot\boldsymbol{w}=N$ the model is called spherical perceptron.
```

> [!notation]
> - $\operatorname{sign}$ — the sign of its argument: $+1$ if it is positive, $-1$ if it is negative, and $0$ if it is zero.

## Remarks

- The source writes the input dimension as `N` and the weights as `w_i`; this note writes $d$ and $w$, following the wiki's sizes.
- The binary variant of the source constrains each coordinate to $\pm 1$ instead. The two variants have different solution spaces: the spherical one is convex for a non-negative margin, while the binary one is not (source, Section 2.2).