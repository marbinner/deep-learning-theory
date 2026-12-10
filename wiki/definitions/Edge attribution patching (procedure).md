---
type: definition
kind: procedure
summary: Edge attribution patching scores every edge of a model's computational graph by a first-order approximation to the effect of replacing its activation, using two forward passes and one backward pass, and keeps the top-scoring edges.
axis: [algorithm]
source: "[[syed2023attribution]]"
locator: "Sections 3.2 and 3.3"
review: draft
---

**Edge attribution patching** (EAP) is a procedure that assigns every edge of a model's computational graph an importance score and keeps the $k$ edges with the largest absolute score. For an edge $e$ with activation $z_e$ on the clean prompt and $z_e'$ on the corrupted prompt, the change in the metric $\Phi$ caused by replacing the activation is approximated by the first-order term of a Taylor expansion,
$$
s_e = (z_e' - z_e)^\top \nabla_{z_e} \Phi,
$$
where the gradient is taken at the clean activation, and the importance of the edge is $|s_e|$, averaged over the task's prompt pairs. All the gradients come from one backward pass, so the score of every edge costs two forward passes and one backward pass, independently of the number of edges. The procedure then sorts the scores and keeps the top $k$ edges, over a sweep of $k$ when a ROC curve is drawn.

```quote
We can use the insights from Section 3.2 to build an automated circuit discovery algorithm. This takes two steps: i) use Equation (2) to obtain absolute attribution scores for the importance of all edges in the computational graph and then ii) sort these scores and keep the top $k$ edges in a circuit. We use Edge Attribution Patching (EAP) to refer to this algorithm.
```

> [!notation]
> - $e$ — an edge of the computational graph.
> - $z_e$ — the activation of the edge on the clean prompt; $z_e'$ is its activation on the corrupted prompt.
> - $s_e$ — the attribution score of the edge: the approximated change in the metric $\Phi$ when the edge is patched.
> - $\Phi$ — the metric of the task: a real number that measures the extent to which the model performs it.

## Remarks

The paper applies the approximation to edges and notes that it also applies to nodes and other components. It uses the task-specific metrics rather than the KL divergence, because the gradient of the KL divergence is zero when the model is run unablated on the clean input, so the approximation would be zero for every edge. [[hanna2024faithfulness]] write the same score for an edge from a node u to a node v, in their notation, and call the procedure EAP, after Nanda's attribution patching. EAP is one of the algorithms on [[Automated circuit discovery]].
