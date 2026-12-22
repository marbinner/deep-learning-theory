---
type: assumption
summary: "The network is the average of units with a Lipschitz activation, only the weight vectors are trained, and the mean change of the overlaps in one step of SGD is a Lipschitz function of the overlaps."
axis: architecture
source: "[[veiga2022phase]]"
locator: "Eq. (4), Section 2; Theorem 3.1, conditions 2 and 3, Section 3"
models: ["[[Two-layer network]]"]
review: draft
---

The network with $m$ units is

$$f(x; \theta) = \frac1m \sum_{j=1}^{m} \varphi(w_j^\top x),$$

and training moves the weight vectors $w_j \in \mathbb{R}^d$ only. Two things are asked of it:

- The activation $\varphi$ is Lipschitz.
- The expected change of the overlaps in one step of SGD, divided by the time that the step counts for, is a Lipschitz function of the overlaps. The overlaps are the inner products of the weight vectors with each other and with those of the teacher, divided by $d$.

```quote
the activation function $\sigma$ is $L$-Lipschitz, [...] the function $\psi:\R^{(p+k)\times(p+k)}\rightarrow\R^{(p+k)\times(p+k)}$ is $L^{\prime}$-Lipschitz.
```

## Remarks

- The second condition is about the network and the teacher together. The source says that it can be checked where the function is known explicitly, and computes it for the error function.
- For ReLU units the second condition fails where two weight vectors are parallel. There the function is Lipschitz only in the square root of the matrix of the overlaps.
- [[Average of units with a bounded activation that has two bounded derivatives]] is a neighbouring condition on the activation alone.
