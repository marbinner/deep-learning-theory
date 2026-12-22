---
type: assumption
summary: The loss is twice continuously differentiable, and at every prediction its gradients in the prediction, over all labels, span the whole output space.
axis: objective
source: "[[tran2026conservation]]"
locator: "Section 2 and Section 3"
implies: ["[[Loss differentiable in the prediction]]"]
review: draft
---

The loss $\ell(\hat y, y)$ on one example is twice continuously differentiable in the prediction $\hat y \in \mathbb{R}^c$. For every $\hat y$, the gradients $\nabla_{\hat y} \, \ell(\hat y, y)$, taken over all labels $y$, span $\mathbb{R}^c$.

```quote
However, in most of their analysis, $\mathcal{V}_{\ell}$ is taken to be $\mathbb{R}^{d_{\text{out}}}$, as this assumption holds for a broad class of commonly used regression losses. Throughout the remainder of this paper, we adopt the assumptions introduced in Section 2, and in particular we also assume that $\mathcal{V}_{\ell}=\mathbb{R}^{d_{\text{out}}}$.
```

> [!notation]
> - $c$ — the output dimension.

## Remarks

- The squared loss meets it. The softmax cross-entropy does not: the entries of its gradient in the logits add up to zero.
- Under this condition a function is conserved for every dataset exactly if its gradient is orthogonal to the gradient of every output at every input, so that the loss drops out of the question.
