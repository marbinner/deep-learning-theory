---
type: definition
kind: procedure
summary: ACDC prunes the edges of a model's computational graph from the output to the input, removing an edge whenever its removal raises the KL divergence from the whole model by less than a threshold.
axis: [algorithm]
source: "[[conmy2023towards]]"
locator: "Section 3, Algorithm 1"
review: draft
---

**Automatic Circuit DisCovery** (ACDC) is a procedure that takes a computational graph $G$ of a model at a chosen granularity, a task of clean and corrupted prompts with a metric, and a threshold $\tau > 0$, and returns a subgraph $\tilde{G} \subseteq G$. The nodes of $G$ are sorted from the output to the input. The procedure starts with $\tilde{G} = G$ and visits the nodes in that order; at a node $v$ it tries each parent $u$ of $v$ in turn and removes the edge $u \to v$ permanently if the average KL divergence between the model's output distribution and the output distribution of the pruned subgraph rises by less than $\tau$. An edge outside the subgraph is replaced by its activation on the corrupted prompt of the task, so the subgraph's prediction is $\tilde{G}(x_i, x_i')$ for the clean prompt $x_i$ and its corrupted partner $x_i'$. The result is a sparse subgraph that keeps the model's behaviour on the task.

```quote
Informally, a run of ACDC iterates from outputs to inputs through the computational graph, starting at the output node, to build a subgraph. At every node it attempts to remove as many edges that enter this node as possible, without reducing the model’s performance on a selected metric. Finally, once all nodes are iterated over, the algorithm (when successful) finds a graph that i) is far sparser than the original graph and ii) recovers good performance on the task.
```

> [!notation]
> - $G$ — the computational graph of the model, at the chosen granularity; $\tilde{G}$ is a subgraph of it, the one that the procedure prunes.
> - $v$ — a node of the computational graph.
> - $u$ — a node of the computational graph.
> - $\tau$ — the threshold: an edge is removed when the KL divergence rises by less than this.
> - $D_{\mathrm{KL}}(G \,\Vert\, \tilde{G})$ — the average KL divergence between the model's output distribution and that of the subgraph, over the task's prompts.

## Remarks

The order in which the parents of a node are tried is a hyperparameter of the procedure; [[conmy2023towards]] use the order from later-layer MLPs and heads to earlier ones and from higher- to lower-indexed heads, and report one case in which the order changed the result. The paper writes the KL divergence as `D_{KL}(G(x_i)||H(x_i,x_i'))`, with `H` for the subgraph; this note translates it into $D_{\mathrm{KL}}(G \,\Vert\, \tilde{G})$, the average over the task's prompts, as the paper does. In the induction experiments of Section 4.2 the subgraph is evaluated on a held-out test set; the procedure itself is defined on the task's dataset. ACDC is one of the algorithms on [[Automated circuit discovery]]; the paper also adapts subnetwork probing and head importance score for pruning to the same task.
