---
type: assumption
summary: The labels are the values of the target function, with no noise added to them.
axis: target
source: "[[ghorbani2021linearized]]"
locator: "Section 3.1, Theorem 3"
models: ["[[Linear regression]]", "[[Random features model]]"]
review: draft
---

The labels are the values of the target function on the training inputs,

$$y_i = f^\star(x_i),$$

with no noise added.

```quote
Let $\{f_{d}\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))\}_{d\geq 1}$ be a sequence of functions, ${\bm{x}}_{i}\}_{i\in[n]}\sim_{iid}{\sf Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$
with $y_{i}=f_{d}({\bm{x}}_{i})$.
[...]
Notice however that the controlling factor is not the number of neurons $N$, but instead the sample size $n$.
```

## Remarks

- The source takes noiseless labels only where its lower bound holds; its upper bound for kernel ridge regression takes Gaussian label noise of variance $\sigma^2$ (Section 3.2, Theorem 4), and the two errors differ by that variance.
- A statement without this condition says nothing about the noise: a target that the kernel cannot represent leaves an error of the size of the part of the target that is out of reach, whether or not noise is added.
