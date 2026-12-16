---
type: assumption
summary: "Every differentiable model in the hypothesis class maps inputs into the interval [-1,1]."
axis: architecture
source: "[[karchmer2025power]]"
locator: "Section 3.1 and Section 3.2"
review: draft
---

Every differentiable model in the hypothesis class maps its inputs into the closed interval $[-1,1]$.

```quote
A $p$-parameter differentiable model $\mathbf{w}=(w_{1},\cdots w_{p})$ is a function $f_{\mathbf{w}}:Xightarrow[-1,1]$, and for every $x\in X$ there is a gradient $
abla_{\mathbf{w}}f_{\mathbf{w}}(x)$ on almost every $\mathbf{w}\ineal^{p}$ (not including sets of measure 0). Note the bounded range of the mode.
```

## Remarks

- The source states the bounded range in its definition of a differentiable model in Section 3.1 and again in the hypothesis class of Theorem 3.3 in Section 3.2.
- This is an architecture condition of the distribution-free random-feature theorem of [[karchmer2025power]].
