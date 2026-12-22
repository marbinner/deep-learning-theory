---
type: result
summary: "On orthonormal inputs the saddle-to-saddle path of a two-layer ReLU network ends, with high probability, at a squared parameter norm at most of order the square root of the sample size, as the least possible norm is."
rigor: proved
kind: theorem
provenance: published
source: "[[town2026mildly]]"
locator: "Theorem 3 and Eq. (15)"
assumes: ["[[Orthogonal unit training inputs]]", "[[Two-layer ReLU network with an unnormalized readout]]", "[[ReLU units start balanced with random directions and signs at a vanishing scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[The log of the width is small against a root of the smaller number of labels of one sign]]"]
independent-of: [target]
uses: ["[[Jump process of a two-layer ReLU network on orthonormal data]]"]
about: ["[[Implicit bias of homogeneous networks]]", "[[Saddle-to-saddle dynamics]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let the training inputs be [[Orthogonal unit training inputs|orthogonal unit vectors]], and let a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network with an unnormalized readout]] of width $m$ [[ReLU units start balanced with random directions and signs at a vanishing scale|start balanced with random directions and signs]]. Let $n_{+}$ and $n_{-}$ be the numbers of positive and of negative labels, and $\bar n = \min(n_{+}, n_{-})$. If [[The log of the width is small against a root of the smaller number of labels of one sign|the width is not too large]], $\log m = o(\bar n^{1/8} / \log \bar n)$, then the last value $\theta_{\mathrm{end}}$ of the [[Jump process of a two-layer ReLU network on orthonormal data|jump process]] satisfies

$$\frac{1}{2} \lVert \theta_{\mathrm{end}} \rVert^2 \le 5 \bigl( \sqrt{n_{+}} + \sqrt{n_{-}} \bigr) \max_i |y_i|$$

with probability at least $1 - \exp(-\Omega(\bar n^{1/8}))$ over the initialization.

The smallest norm of any parameters $\theta_{\min}$ that fit the sample is given by $\frac12 \lVert \theta_{\min} \rVert^2 = \bigl(\sum_{y_i > 0} y_i^2\bigr)^{1/2} + \bigl(\sum_{y_i < 0} y_i^2\bigr)^{1/2}$. When the labels are bounded and bounded away from zero, both are of order $\sqrt n$, so the path ends within a constant factor of the least squared norm. The bound is about the end of training in the limit $\alpha \to 0$, and it does not depend on the width.

```quote
Let $n_{+}=|I_{+}|$, $n_{-}=|I_{-}|$, and $\bar{n}=\min(n_{+},n_{-})$. Under Assumptions 1 and 3, if $\log(m)=\lito(\bar{n}^{1/8}/\log(\bar{n}))$, then the final output of Algorithm 1 satisfies [...] with probability at least $1-\exp(-\Omega(\bar{n}^{1/8}))$ over the network initialization.
```

> [!notation]
> - $n_{+}$ — the number of positive labels.
> - $n_{-}$ — the number of negative labels.
> - $\bar n$ — the smaller of the two numbers of labels of one sign.
> - $\theta_{\mathrm{end}}$ — the parameters at the last value of the jump process.
> - $\theta_{\min}$ — parameters of the smallest Euclidean norm among those that fit the training sample.

## Proof

In the source, Appendix E. Each new unit fits about half of the labels of its sign that are left, so after about $\log n$ jumps almost all are fitted. A union bound over the choices of the first $\log n$ units replaces a study of the order in which they come.

## Remarks

- That the path ends at a solution, and that this value is the limit of gradient flow, is [[Gradient flow on orthonormal data adds one ReLU unit at a time as the initialization vanishes]], with the conditions of that theorem. The bound itself needs no lower bound on the width; a width of order $\log n$ is needed to fit the sample.
- The path does not reach the smallest norm in this range of widths. The source cites an earlier paper for that and does not prove it here (Section 5).
- The source makes the comparison for uniformly bounded labels. The least norm is of order $\sqrt n$ only if enough labels stay away from zero, so the statement above adds that condition.
