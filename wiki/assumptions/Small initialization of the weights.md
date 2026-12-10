---
type: assumption
summary: The weights of the network start with a small variance, so that the product of the layers is near the zero matrix at the start of training.
axis: initialization
source: "[[shan2021theory]]"
locator: "Section 5.1"
review: draft
---

The weights of the network are initialized at random with a variance that is small, so that the network's output and the product of its weight matrices are close to zero at the start of training.

```quote
We consider deep linear networks of arbitrary depth with $L$ hidden layers and a scalar output, given by $f(\bm{x})=\bm{w}^{L+1\top}\bm{W}^{L}...\bm{W}^{1}\bm{x}$. We assume a small initialization and gradient flow training dynamics.
```

## Remarks

- The source uses the small initialization so that the conservation law of the weight products gives approximately balanced layers, and each weight matrix is approximately rank one (Section 5.1 and Appendix A).
- The condition is about the initialization alone; the algorithm, gradient flow, is a condition of its own.
