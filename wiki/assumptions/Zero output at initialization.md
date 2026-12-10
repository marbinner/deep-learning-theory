---
type: assumption
summary: The model's output is the zero function at the initialization.
axis: initialization
source: "[[chizat2019lazy]]"
locator: "Section 2.2, Theorem 2.2"
review: draft
---

The output of the model is the zero function at the initialization: `h(w_0) = 0`, where $w_0$ are the parameters at the start of training and `h` the function the model computes from its parameters. This is the condition of Theorem 2.2 of [[chizat2019lazy]], which gives lazy training at a large output scale.

```quote
Assume that $h(w_{0})=0$. Given a fixed time horizon $T>0$, it holds $\sup_{t\in[0,T]}\|w_{\alpha}(t)-w_{0}\|=O(1/\alpha)$,
[...]
For supervised machine learning problems, the bound on $\|w_{\alpha}(t)-\bar{w}_{\alpha}(t)\|$ implies that $\alpha h(w_{\alpha}(T))$ also generalizes like $\alpha\bar{h}(\bar{w}_{\alpha}(T))$ outside of the training set for large $\alpha$, see Appendix A.3.
```

## Remarks

- The source writes the model `h`; this note does not give it a symbol of its own.
- The source lists the ways to ensure it for a two-layer network in its Section 1.2: "For neural networks, there are various ways to ensure `h(w_{0})=0`, see Section 3." In the two-layer experiment of Section 3.1 it is the symmetrized initialization, which sets half of the output neurons to the negatives of the other half with equal inputs: the model is `h(w_{a},w_{b})=h_{m/2}(w_{a})-h_{m/2}(w_{b})` with `w_{a}(0)=w_{b}(0)`, and this "guaranties zero output at initialization".
- A model whose output is positively homogeneous of degree at least two has zero output at the all-zero initialization ([[Zero initialization]]); the condition is weaker than that, as the symmetrized initialization of the source shows.
- The condition is about the initialization only; the scale of the output and the time horizon are conditions of the theorem that uses it, not of this assumption.
