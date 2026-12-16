---
type: definition
kind: procedure
summary: A greedy layer-local learning procedure that runs two forward passes, increasing a goodness measure on real data and decreasing it on negative data.
axis: algorithm
source: "[[hinton2022forward]]"
locator: "Section 2"
review: draft
---

The **Forward-Forward algorithm** is a greedy multi-layer learning procedure that replaces the forward and backward passes of backpropagation by two forward passes operating in the same way on different data. The positive pass runs on real data and adjusts the weights to increase a goodness measure in every hidden layer; the negative pass runs on negative data and adjusts them to decrease that goodness. In the version of the source, the goodness of a layer is the sum of the squared activities of its rectified linear units before layer normalization, and the length of the activity vector before layer normalization is used only for the local goodness while its orientation is passed to the next layer.

```quote
The Forward-Forward algorithm is a greedy multi-layer learning procedure inspired by Boltzmann machines (Hinton and Sejnowski,, 1986) and Noise Contrastive Estimation (Gutmann and Hyvärinen,, 2010). The idea is to replace the forward and backward passes of backpropagation by two forward passes that operate in exactly the same way as each other, but on different data and with opposite objectives. The positive pass operates on real data and adjusts the weights to increase the goodness in every hidden layer. The negative pass operates on "negative data" and adjusts the weights to decrease the goodness in every hidden layer. This paper explores two different measures of goodness – the sum of the squared neural activities and the negative sum of the squared activities, but many other measures are possible.
[...]
where $y_{j}$ is the activity of hidden unit $j$ before layer normalization.
[...]
To put it another way, the activity vector in the first hidden layer has a length and an orientation. The length is used to define the goodness for that layer and only the orientation is passed to the next layer.
```

## Remarks

The source describes two goodness measures, the sum of squared activities and the negative sum of squared activities, and says that many other measures are possible. The negative data may be supplied externally or predicted by the network through top-down connections.
