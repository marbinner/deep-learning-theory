---
type: assumption
axis: architecture
summary: "Every path in the computation graph of a ReLU message-passing network is activated with the same probability."
source: "[[digiovanni2023oversquashing]]"
locator: "Assumption 5.1"
review: draft
---

In a [[ReLU message-passing network with residual connections|ReLU message-passing network with residual connections]], all paths in the computation graph of the model are activated with the same probability of success $\rho$, so that the expected sensitivity can be expanded over paths that each survive with probability $\rho$.

> [!notation]
> - $\rho$ — the common probability that a path in the computation graph of the model is activated.

```quote
All paths in the computation graph
of the model are activated with the same probability of
success $\rho$.
```

## Remarks

The source states the assumption following Kawaguchi (2016) and Xu et al. (2018) and uses it to take the expectation of the Jacobian obstruction over activation patterns. It restricts the activation behavior of the network rather than the data or the training algorithm.
