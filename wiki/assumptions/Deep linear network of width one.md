---
type: assumption
summary: The network computes the product of one scalar weight per layer, a deep linear network every layer of which has a single unit.
axis: architecture
source: "[[shamir2019exponential]]"
locator: "Equation (2)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a [[Deep linear network (definition)|deep linear network]] of depth $L$ whose every layer has one input and one output, so that it computes the product $w_1 w_2 \cdots w_L$ of the weights of its $L$ units, each a scalar, times its input. There are no biases and no shortcuts.

```quote
In this paper, we consider a simpler special case of Eq. (1), where the matrices $W_{1},\ldots,W_{k}$ are all scalars:
```

## Remarks

- The source writes the depth as `k`. In this case the training objective is a function of the product of the weights alone, and the gradient with respect to the weight of one layer is the derivative of that function times the product of the other weights.
