---
type: definition
kind: procedure
summary: AtP* scores the nodes of a model's computational graph by a first-order approximation to the effect of patching them, recomputing the attention softmax for queries and keys and averaging estimates with one layer's gradient dropped.
axis: [algorithm]
source: "[[kramar2024atp]]"
locator: "Sections 3.1 and 3.1.2"
review: draft
---

**Attribution patching with a query-key correction and gradient dropout** (AtP*) is a procedure that scores the nodes of a model's computational graph, rather than its edges. The contribution of a node $u$ is the magnitude of the expected change in the metric $\Phi$ when the node's activation on the clean prompt is replaced by its activation on the reference prompt, over prompt pairs; attribution patching approximates it by the first-order term
$$
(a_u' - a_u)^\top \nabla_{a_u} \Phi
$$
at the clean activation, which costs two forward passes and one backward pass for all nodes. AtP* changes this in two ways. For a query or a key node, it recomputes the attention softmax after the replacement and takes the linear approximation from the attention weights onward, because the gradient is a poor approximation where the softmax is saturated. And in **GradDrop**, for each layer $l$ it computes the estimates with the gradient of that layer's contribution to the residual stream set to zero, then averages the absolute estimates over the $L$ layers and scales by $L/(L-1)$.

```quote
We propose a variant of AtP called AtP∗, with two changes to address these failure modes while retaining scalability: – When patching queries and keys, recomputing the attention softmax and using a gradient based approximation from then on, as gradients are a poor approximation to saturated attention. – Using dropout on the backwards pass to fix brittle false negatives, where significant positive and negative effects cancel out.
```

> [!notation]
> - $u$ — a node of the computational graph.
> - $a_u$ — the output of the node $u$ on the clean prompt; $a_u'$ is its output on the corrupted prompt.
> - $\Phi$ — the metric of the task: a real number that measures the extent to which the model performs it.

## Remarks

The paper calls the metric $\mathcal{L}$; this note translates it into $\Phi$, to keep it apart from the depth $L$, which the wiki declares. GradDrop is the name that the paper gives to the second change. The two changes address two failure modes of attribution patching: queries and keys whose gradient does not reflect a saturated softmax, and cancellation between the direct and the indirect effect of a node. AtP* is one of the algorithms on [[Automated circuit discovery]].
