---
type: definition
kind: procedure
summary: EAP-IG scores the edges of a model's computational graph by the average gradient along the line from the corrupted to the clean input embeddings, which stays non-zero where the gradient at the clean input vanishes.
axis: [algorithm]
source: "[[hanna2024faithfulness]]"
locator: "Section 3, Eq. (3)"
review: draft
---

**Edge attribution patching with integrated gradients** (EAP-IG) is [[Edge attribution patching (procedure)|edge attribution patching]] in which the gradient at the clean activation is replaced by the average of the gradients along the straight line from the corrupted to the clean input embeddings, in the manner of integrated gradients. For an edge from a node $u$ to a node $v$, with the output $a_u$ of $u$ on the clean prompt and $a_u'$ on the corrupted prompt, and with $r$ and $r'$ the sequences of input embeddings on the clean and the corrupted prompt, the score is
$$
(a_u' - a_u)\,\frac{1}{J}\sum_{j=1}^{J}\frac{\partial \Phi\!\left(r' + \frac{j}{J}(r - r')\right)}{\partial a_v},
$$
where $J$ is the number of steps that approximate the integral. The score is an absolute score, and as in edge attribution patching the paper selects edges by its magnitude and not by its sign; which edges a circuit of a given size keeps is a separate choice, which the paper makes with a greedy search over these scores (Appendix E). The model is run on blended inputs of the two prompts, and the gradient along the path is not zero where the gradient at the clean input alone is zero; EAP-IG therefore allows the use of losses like the KL divergence, whose gradient is zero at the clean input and so gives every edge the score zero in EAP.

```quote
We can then combine EAP and IG into a new method, edge attribution patching with integrated gradients (EAP-IG). [...] The EAP-IG score of an edge $(u,v)$ is $(z^{\prime}_{u}-z_{u})\frac{1}{m}\sum_{k=1}^{m}\frac{\partial L(z^{\prime}+\frac{k}{m}(z-z^{\prime}))}{\partial z_{v}}$.
```

> [!notation]
> - $u$ — a node of the computational graph.
> - $v$ — a node of the computational graph.
> - $a_u$ — the output of the node $u$ on the clean prompt; $a_u'$ is its output on the corrupted prompt.
> - $r$ — the sequence of input embeddings on the clean prompt; $r'$ is the sequence on the corrupted prompt.
> - $J$ — the number of steps that approximate the integral over the path.
> - $\Phi$ — the metric of the task: a real number that measures the extent to which the model performs it.

## Remarks

[[hanna2024faithfulness]] select $J = 5$ and justify it in their Appendix C; in theory the procedure costs $J$ times as much as edge attribution patching, since it needs a gradient at each of the $J$ steps, and the paper says that in practice this is only 5 forward and backward passes over the data and is not a significant slowdown at that value. The paper writes the input embeddings as `z` and `z'`, the node output as `z_u`, the metric as `L` and the number of steps as `m`; this note translates them into $r$, $a_u$, $\Phi$ and $J$, because $m$ is the width elsewhere in this wiki. EAP-IG is one of the algorithms on [[Automated circuit discovery]].
