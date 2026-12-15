---
type: assumption
summary: The weights of the network start with a small variance, so that the conservation law of the weight products gives approximately balanced layers.
axis: initialization
source: "[[shan2021theory]]"
locator: "Section 5.1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The weights of the network are initialized at random with a variance that is small. Under this condition the conservation law of the weight products gives approximately balanced layers, and each weight matrix is approximately rank one.

```quote
We consider deep linear networks of arbitrary depth with $L$ hidden layers and a scalar output, given by $f(\bm{x})=\bm{w}^{L+1\top}\bm{W}^{L}...\bm{W}^{1}\bm{x}$. We assume a small initialization and gradient flow training dynamics.
```

## Remarks

- The source uses the small initialization so that the conservation law of the weight products gives approximately balanced layers, and each weight matrix is approximately rank one (Section 5.1 and Appendix A). These are what the source derives from the condition, not what the condition says: the source assumes only that the variance is small, and does not say that the network's output or the product of the weight matrices is close to zero at the start of training.
- The condition is about the initialization alone; the algorithm, gradient flow, is a condition of its own.
