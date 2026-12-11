---
type: result
summary: In an attribution graph with stop-gradients on the nonlinearities, the preactivation of a feature node is the sum of the weights of the edges into it, so the edges give a linear decomposition of its activity.
rigor: proved
kind: proposition
provenance: published
source: "[[Ameisen et al. 2025]]"
locator: "Attribution Graphs, Constructing an Attribution Graph for a Prompt"
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Attribution graphs]]"]
review: draft
---

In the [[Attribution graph]] of a [[Local replacement model]], with stop-gradients on every model nonlinearity, the source states that the preactivation of a feature node $s'$ is the sum of its incoming edges. With the source's definition of the edge weight, that sum is

$$\mathrm{pre}_{s'} = \sum_{s \in \mathcal{S}_{s'}} A_{s \to s'} = \sum_{s \in \mathcal{S}_{s'}} a_s V_{s \to s'},$$

where $\mathcal{S}_{s'}$ is the set of nodes at earlier layers and at equal or earlier token positions than $s'$. The source prints the identity as $h_t = \sum_{\mathcal{S}_t} w_{s \to t}$, the sum of its virtual weights. This note reads that display with the source's own definition $A_{s \to t} = a_s w_{s \to t}$: so read, the display omits the source activations, and the sum of the incoming edges is the sum of the edge weights written above. The edges of the graph therefore give a linear decomposition of each feature's activity: no term of the sum depends on the activation of another feature in a way that the edge weight does not already carry.

```quote
Because we have added stop-gradients to all model nonlinearities in the computation above, the preactivation h_t of any feature node t is simply the sum of its incoming edges in the graph: h_t = \sum_\mathcal{S_t} w_{s \rightarrow t} where S_t is the set of nodes at earlier layers and equal or earlier context positions as t. Thus the attribution graph edges provide a linear decomposition of each feature's activity.
```

> [!notation]
> - $\mathrm{pre}_{s'}$ — the preactivation of the feature node $s'$ in the local replacement model.
> - $\mathcal{S}_{s'}$ — the set of nodes at earlier layers and at equal or earlier token positions than the feature node $s'$.

## Proof

In the source, in the section that constructs the graph. The edge weight from a source feature $s$ to a target feature $s'$ is $A_{s \to s'} = a_s V_{s \to s'}$, where $V_{s \to s'}$ is the virtual weight, the derivative of the preactivation of $s'$ with respect to the activation of $s$, taken with stop-gradients on the MLP outputs, the attention patterns and the normalization denominators. The preactivation of $s'$ is a function of the residual stream at its position and layer, and that residual stream is the sum of the outputs of the earlier components, each of which reaches $s'$ through one of the linear paths that the virtual weight sums. Because the preactivation is linear in the source activations once the stop-gradients are applied, the derivative of the sum with respect to the activation of $s$ is the coefficient $V_{s \to s'}$, and the contribution of $s$ is $a_s V_{s \to s'} = A_{s \to s'}$. Summing over the sources gives the preactivation.

## Remarks

- The result is what makes the graph readable as a circuit: a feature's preactivation is the sum of its input edges, and a path from an embedding to a logit is the product of its edges.
- It holds by construction in the local replacement model, not in the underlying model. In the underlying model the same identity holds only up to the reconstruction error of the transcoder, which the error nodes record.
- The source states it for the feature nodes; the same argument gives the preactivation of an output node as the sum of its input edges.
