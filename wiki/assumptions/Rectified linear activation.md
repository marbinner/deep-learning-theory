---
type: assumption
summary: "Every layer applies the rectified linear unit elementwise to its pre-activation."
axis: architecture
source: "[[oono2020graph]]"
locator: "Section 3.2"
review: draft
---

Every layer of the network applies the activation $\varphi(x) = \max(x, 0)$ elementwise to its pre-activation. [[oono2020graph]] states its dynamical system and both of its theorems for this activation, because its proof uses the fact that the rectified linear unit is the projection onto the non-negative cone, which agrees with the non-negativity of the eigenvector of the largest eigenvalue of the graph operator.

```quote
where $\sigma:{\mathbb{R}}^{N\times C}\to{\mathbb{R}}^{N\times C}$ is an element-wise ReLU function (Krizhevsky et al., 2012) defined by $\sigma(X)_{nc}:=\max(X_{nc},0)$ for $n\in[N],c\in[C]$.
```

## Remarks

The source writes the activation as `σ`; this wiki writes the activation as $\varphi$ and reserves $\sigma$ for a standard deviation. The source states that its analysis is limited to this activation, because the proof needs ReLU to be a projection, and that extending the result to a sigmoid or a leaky rectified linear unit is "far from trivial".