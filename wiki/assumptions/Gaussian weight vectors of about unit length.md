---
type: assumption
summary: "The weight vectors of the hidden units start as independent Gaussian vectors whose entries have the inverse of the input dimension as their variance, so that each has a length of about one."
axis: initialization
source: "[[zhou2026learning]]"
locator: "Eq. (3), Section 2"
review: draft
---

The weight vectors of the hidden units start as independent draws $w_j(0) \sim \mathcal{N}(0, I_d / d)$. In a high dimension each has a norm close to one, and the output of a network that averages its units is not small.

```quote
The initialization above is standard. Each neuron is initialized with $\left\|{\bm{w}}_{i}(0)\right\|_{2}\approx 1$. This is in contrast to small-initialization analyses, where $\left\|{\bm{w}}_{i}(0)\right\|_{2}\ll 1$ so that the network output is initially negligible and remains so for a long time
```
