---
type: assumption
summary: The network has depth at least two and a number of neurons that grows without bound as the input dimension grows.
axis: regime
source: "[[livni2014computational]]"
locator: "Corollary 1"
review: draft
---

The network has depth at least two and a number of neurons that grows without bound as the input dimension $d$ grows, while the learning algorithm must run in time polynomial in $d$. The depth is fixed at any value from two upward; the size that grows is the number of neurons.

```quote
For every $t\geq 2,n=\omega(1)$, the class $\mathcal{N}_{t,n,\sigma_{0,1}}$ is not efficiently learnable (under the complexity assumption given in [12]).
```

## Remarks

- The source writes the number of neurons as `n`; this wiki writes $n$ for the number of training examples, so this note writes the size in words.
- This is a condition on the regime and not on the architecture: the definition of the threshold network is the same at every size, and what grows is the size at which the hardness is stated.
- The input dimension is not fixed: the number of neurons grows without bound as $d$ grows.
