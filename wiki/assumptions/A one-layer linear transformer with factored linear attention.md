---
type: assumption
summary: The model is one layer of a transformer with linear attention and no softmax bottleneck, in which the attention depends on the positions alone through a factorization of the query and the key.
axis: architecture
source: "[[sabbaghi2024]]"
locator: "Section 5, the linear attention model"
review: draft
---

The model is one layer, with linear attention in place of a softmax: the weight a token puts on another is an inner product of its key with the other's query, and the layer's output is the unnormalized sum of the value vectors. The query and the key factor so that the attention depends on the position pair alone and not on the tokens at those positions, which decouples the positional vectors from the input; for the relative case the source takes the version in which the weight on a token depends on the distance to it.

```quote
We will train a simplified linear Transformer on this task: [...] One layer of a transformer architecture, specifically the linear modification (no Softmax bottleneck), has been deployed as the main tool in some recent work [...] to analyze the dynamics of training. [...] In this model, the positional vectors and the input are decoupled. This is to isolate the attention to only depend on the position, as to be consistent with the task.
```

## Remarks

- The condition fixes the function class and says nothing about the training: it is a condition on the architecture and not on the [[Gradient descent (definition)|optimizer]] or on the loss.
- The decoupling is a simplification the source states for its own proof: it isolates the attention to depend on the position alone, "to be consistent with the task", and the source presents the result as explaining the encodings of a full transformer rather than as a statement about this layer.
- It is a specialization of the [[Linear attention model (definition)|linear attention layer]], which fixes the layer and not the number of layers or the factorization of the query and the key.