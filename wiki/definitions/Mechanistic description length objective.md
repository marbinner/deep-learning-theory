---
type: definition
kind: object
summary: The objective that minimizes the description length of the mechanistic components a decomposition uses per data point, traded off against faithfulness to the target's parameters.
axis: objective
source: "[[braun2025apd]]"
locator: "Section 2"
review: draft
---

The **mechanistic description length objective** trains a decomposition of a trained network's parameters so that the description of the mechanistic components it uses, per data point over the training dataset, is as short as possible, while the sum of the components stays faithful to the target's parameters. It is the objective of [[Attribution-based Parameter Decomposition (definition)|APD]], and is realised as a weighted sum of a faithfulness loss, a minimality loss and a simplicity loss.

```quote
APD aims to minimize the description length of the mechanistic components used by the network per data point over the training dataset. It decomposes the network's parameters $\theta^{*}\in\mathbb{R}^{N}$ into a set of parameter components and directly optimizes them to be faithful, minimal, and simple.
```

## Remarks

- The three losses are the faithfulness loss of [[Squared loss|squared error]] on the parameters, the minimality loss that trains the top-$k$ attributed components to reproduce the target's output, and the simplicity loss that penalizes components spanning more ranks or layers than necessary; their coefficients are set per experiment.
- [[bushnaq2025spd]] train their subcomponents with a stochastic-reconstruction loss and importance-minimality losses instead, which is not a condition this wiki states.
