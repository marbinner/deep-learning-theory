---
type: definition
kind: property
summary: "A property of a message-passing GNN on a task with long-range dependencies: information from an exponentially growing receptive field is compressed into fixed-size node vectors, so distant messages arrive distorted or not at all."
source: "[[alon2021bottleneck]]"
locator: "Section 1"
review: draft
---

**Oversquashing** is the failure of a [[Message-passing GNN|message-passing GNN]] on a task whose answer depends on the interaction of nodes at a distance: in a graph that branches, the number of nodes within $r$ hops of a node grows exponentially with $r$, so the features of all of them must be compressed into the fixed-size vector that the node carries, and the messages that reach the node are distorted summaries in which the information of distant nodes is lost. The network then fails to propagate messages originating from distant nodes, learns only short-range signals from the training data, and performs poorly when the prediction task depends on long-range interaction. [[alon2021bottleneck]] call the structural properties of the graph that lead to this compression *bottlenecks*, and [[topping2022understanding]] measure the failure through the sensitivity of a node's representation to a distant feature, the Jacobian $\partial h_v^{(l')}/\partial x_u$, where $h_v^{(l')}$ is the feature vector of node $v$ after $l'$ layers and $x_u$ the input feature of node $u$.

> [!notation]
> - $r$ — the problem radius: the range of interaction between nodes that a task requires, counted in hops. The source writes it `r`.

```quote
However, as the number of layers increases, the number of nodes in each node’s receptive field grows exponentially. This causes over-squashing: information from the exponentially-growing receptive field is compressed into fixed-length node vectors. Consequently, the graph fails to propagate messages flowing from distant nodes, and learns only short-range signals from the training data.
```

## Remarks

The term was named by [[alon2021bottleneck]], who introduced it as an explanation for the struggle of GNNs to propagate information between distant nodes; [[topping2022understanding]] give it its first precise description, through the Jacobian of the node representations, and trace it to bottlenecks in the graph through a combinatorial curvature of its edges.

The property is distinct from two neighbours it is often confused with, as both sources separate it from them. **Under-reaching** is a node simply not seeing nodes farther than its number of layers; over-squashing can occur even when every distant node is reachable, as [[alon2021bottleneck]] show on QM9, whose graph diameters are below the number of layers for at least 90% of the examples. **Oversmoothing** is the collapse of the features of different nodes towards one another as layers stack ([[Oversmoothing (definition)]]); the two occur in different kinds of problems, and [[alon2021bottleneck]] give a tree on which over-squashing occurs with no oversmoothing, and a triangle on which the reverse holds. The property is the subject of the [[Oversquashing]] page; this page states what the term means so that the results on [[Graph neural networks]] can name it.