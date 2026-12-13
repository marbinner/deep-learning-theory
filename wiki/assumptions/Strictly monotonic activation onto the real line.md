---
type: assumption
summary: The activation is strictly monotonic and takes every real value, as Leaky-ReLU does and ReLU does not.
axis: architecture
source: "[[nguyen2019connected]]"
locator: "Assumption 2.1"
review: draft
---

The activation $\varphi$ is strictly monotonic, and its range is the whole real line, so it has a continuous inverse.

```quote
$\sigma$ is strictly monotonic and $\sigma(\mathbb{R})=\mathbb{R}.$ Note that Assumption 2.1 implies that $\sigma$ has a continuous inverse $\sigma^{-1}:\mathbb{R}\to\mathbb{R},$ which is satisfied for Leaky-ReLU.
```

## Remarks

- The source writes the activation as `σ`; this wiki writes $\varphi$.
- The [[ReLU]] does not satisfy it: it is constant on the negative half-line, and its range is the non-negative half-line. A leaky rectified linear unit with a positive slope on the negative side does satisfy it.
