---
type: definition
kind: procedure
summary: EAP-IG scores the edges of a model's computational graph by the average gradient along the straight line from the corrupted to the clean input embeddings, which stays non-zero where the gradient at the clean input vanishes.
axis: [algorithm]
source: "[[hanna2024faithfulness]]"
locator: "Section 3, Eq. (3)"
review: draft
---

**Edge attribution patching with integrated gradients** (EAP-IG) is [[Edge attribution patching (procedure)|edge attribution patching]] in which the gradient at the clean activation is replaced by the average of the gradients along the straight line from the corrupted to the clean input embeddings, in the manner of integrated gradients. For an edge from a node $u$ to a node $v$, with the output $a_u$ of $u$ on the clean prompt and $a_u'$ on the corrupted prompt, and with $r$ and $r'$ the sequences of input embeddings on the clean and the corrupted prompt, the score is
$$
(a_u' - a_u)\,\frac{1}{J}\sum_{j=1}^{J}\frac{\partial \Phi\!\left(r' + \frac{j}{J}(r - r')\right)}{\partial a_v},
$$
where $J$ is the number of steps that approximate the integral. The procedure keeps the edges with the largest absolute score, as edge attribution patching does. Because the model is run on blended inputs, the gradient is not zero where it is zero at the clean input alone, so the score can be used with the KL divergence as the metric.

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

[[hanna2024faithfulness]] select $J = 5$ and justify it in their Appendix C; the procedure costs $J$ backward passes, so $J$ times as much as edge attribution patching, which the paper says is not a significant slowdown at that value. The paper writes the input embeddings as `z` and `z'`, the node output as `z_u`, the metric as `L` and the number of steps as `m`; this note translates them into $r$, $a_u$, $\Phi$ and $J$, because $m$ is the width elsewhere in this wiki. EAP-IG is one of the algorithms on [[Automated circuit discovery]].
