---
type: definition
kind: procedure
summary: A method that learns by gradient descent a rotation of a neural representation under which a high-level causal model is a constructive abstraction of the network.
source: "[[geiger2024finding]]"
locator: "Section 3.5, with Definitions 4 and 5"
review: draft
---

**Distributed alignment search** finds an alignment between a high-level causal model and a low-level network by gradient descent rather than by search over a discrete set of locations. A rotation $\mathbf{A}$ of a chosen neural representation is learned so that, after a distributed interchange intervention that fixes the coordinates in chosen subspaces to the values they take for source inputs, the network's output distribution matches the output of the high-level model under the corresponding intervention. The network and the high-level model are frozen and only the rotation is trained; the target population of variables and the dimension of each subspace are chosen in advance.

```quote
In distributed alignment search (DAS), we find an alignment between one or more high-level variables and disjoint sub-spaces (but not necessarily subsets) of a large neural representation. We define a distributed interchange intervention training objective, use differentiable parameterizations for the space of orthogonal matrices (such as provided by PyTorch), and then optimize the objective with stochastic gradient descent. Crucially, the low-level and high-level models are frozen during learning so we are only changing the alignment.
```

> [!notation]
> - $\mathbf{A}$ — the rotation of the neural representation whose coordinates the alignment uses.

## Remarks

- Definition 4 allows any differentiable loss function that quantifies the distance between two total high-level settings. For the experiments, the loss is the cross entropy between the high-level output distribution and the push-forward under the translation of the low-level output distribution (Section 3.5).
- The rotation is a change of basis, so a high-level variable can be aligned with a direction that is not a coordinate axis and with a set of neurons that overlaps the set of another variable. This is the property that the earlier localist analyses lacked (Section 1).
- The procedure returns an alignment and an interchange intervention accuracy, not a proof that the network uses the high-level algorithm on inputs outside the sample.
- The source writes the rotation as `R`; this note writes it $\mathbf{A}$, because $R$ is the risk of the wiki.
