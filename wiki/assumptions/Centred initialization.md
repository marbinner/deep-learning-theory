---
type: assumption
aliases: [Zero output at initialization, Symmetrized initialization]
summary: The model's output is zero at the initialization, which the source achieves by a centred model or by replicating units with opposite signs.
axis: initialization
source: "[[chizat2019lazy]]"
locator: "Section 2.2"
review: draft
---

The initialization $\theta_0$ of the model $h$ satisfies $h(\theta_0) = 0$: the model outputs the zero function at initialization. The source states Theorems 2.2 and 2.5 under this condition; Theorem 2.3 needs no condition on the initial output, and Theorem 2.4 ([[Training a strongly convex loss in the lazy regime converges linearly]]) allows a small initial output, $\lVert h(\theta_0) \rVert \le C_0$. The condition removes the bias term of the linearization: with $h(\theta_0) = 0$ the renormalized linearized dynamics does not depend on the output scale at all (Section 2.1 of the source).

```quote
We start with a general result that confirms that when $h(w_{0})=0$, taking large $\alpha$ leads to lazy training. We do not assume convexity of $R$.
```

## Remarks

- The source says that in practice the condition is achieved in various ways (Section 2.2 points to Section 3), and illustrates two of them: by a centred model, which replaces the model $\tilde{h}$ by $h(w) = \tilde{h}(w) - \tilde{h}(w_0)$ and does not modify its differential at initialization (Section 3.2), and by a symmetrized initialization, which draws random weights for half of the units of a two-layer network and replicates the other half with opposite output weights, so that the two halves cancel at initialization (Section 3.1).
- For a model with an initial output of bounded norm that is not zero, a large output scale does not by itself make the [[Inverse relative scale]] small, because the distance $\lVert \alpha h(\theta_0) - y^\star \rVert$ then grows with $\alpha$ ([[Large output scale]], Remarks).
- In the experiments of the source, the centred model is what lets the output scale $\alpha$ be the only knob turned (Section 3.2).