---
type: assumption
summary: Training is a number of full-batch gradient descent steps that does not grow with the network, and the rate of each layer grows with the depth and the width so that every layer keeps contributing to the change of the output.
axis: algorithm
source: "[[chaintron2026infinite]]"
locator: "Sections 1.1 and 3.2, Eq. (35)"
review: draft
---

Training is $T$ steps of [[Gradient descent (definition)|gradient descent]] on the risk, over a training sample or over the whole data distribution. The number $T$ is fixed while the width and the depth of the network grow. The learning rate of a layer is a fixed number times a factor that depends on the sizes of the network, chosen so that every layer contributes a change of the output that neither vanishes nor grows with the sizes. For a [[Two-layer residual blocks divided by the depth times the block width|residual network whose two-layer blocks are divided by the depth times the block width]], the rates are $\eta L m$ for the weights inside the blocks and $\eta$ for the two embeddings.

> [!notation]
> - $T$ — the number of gradient descent steps.

```quote
We adopt the unique scaling of block-wise learning rates (LR) that ensures that each block contributes asymptotically to loss decay, as in [9]
```

## Remarks

- [[narovlansky2026early]] trains in the same way with another normalization of the weights: its rates are proportional to the width times the depth for the blocks and to the width for the first and the last layer (Eq. (1.7)).
- The steps are discrete and use the full gradient. Nothing is said about minibatch noise or about a training time that grows with the network.
- [[Rescaled gradient flow on the least-squares loss]] is the version in continuous time for blocks of a fixed size, over a fixed time interval.
