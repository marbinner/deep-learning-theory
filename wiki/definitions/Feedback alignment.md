---
type: definition
kind: procedure
summary: A training rule that sends the output error to hidden layers through a fixed random feedback matrix instead of the transpose of the forward weights.
axis: algorithm
source: "[[lillicrap2014random]]"
locator: "Main text, Eq. (2)"
review: draft
---

A **feedback alignment** training procedure for a three-layer network with one hidden layer replaces the transpose $W^{\top}$ of the forward weight matrix in the hidden-layer update by a fixed random matrix $F$, and adjusts the output weights as backpropagation does. If $e$ is the output error, the update sent to the hidden activations is $F e$ in place of $W^{\top} e$.

> [!notation]
> - $e$ — the output error at the output layer: the derivative of the training objective with respect to the output layer's pre-activation.
> - $F$ — the fixed random feedback matrix, with as many rows as hidden units and as many columns as output units.

```quote
Our new algorithm adjusts $W$ in the same way as backprop ($\Delta W\propto(\partial\mathcal{L}/\partial W)=-\mathbf{e}\mathbf{h}^{T}$), but for $\Delta\mathbf{h}$ it uses a much simpler formula, which needs no information about $W$ or any other synapses but instead sends $\mathbf{e}$ through a fixed random matrix $B$,

$$\Delta\mathbf{h}=B\mathbf{e}$$

(2)

This algorithm, which we call feedback alignment drives down the loss as quickly as backprop does (Fig. 1d).
```

## Remarks

The source writes its feedback matrix as `B`; this wiki uses $F$, because $B$ is the batch size. In the source's notation the hidden update is `\Delta\mathbf{h}=B\mathbf{e}`.
