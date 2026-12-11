---
type: definition
kind: procedure
axis: algorithm
summary: "Stochastic gradient descent that reinitializes, at every update, a small fraction of the hidden units of lowest utility, so that the initial distribution is drawn from throughout training."
source: "[[dohare2023maintaining]]"
locator: "Section 6, Algorithm 1"
review: draft
---

**Continual backpropagation** is [[Stochastic gradient descent (definition)|stochastic gradient descent]] with an extra step after every update: in each hidden layer, a fraction $r$ of the units of lowest utility, among those that are at least a fixed number of updates old, have their incoming weights drawn afresh from the distribution of the initialization and their outgoing weights set to zero. The utility of a unit is a running average of the product of two quantities: its contribution to its consumers, the absolute difference between its output and its running average output multiplied by the sum of the absolute values of its outgoing weights; and its ability to adapt, the inverse of the sum of the absolute values of its incoming weights. A unit whose outgoing weights are zero has zero utility, which is why units younger than the maturity threshold are protected from replacement.

```quote
Continual backpropagation extends the initialization to all time steps, by selectively reinitializing a small fraction of low-utility hidden units at every presentation of a training example. Continual back-propagation performs both gradient descent and selective reinitialization continually.
```

> [!notation]
> - $r$ — the replacement rate: the fraction of the units of a layer that are reinitialized at each update; the source writes it `$\rho$`, a letter this wiki reserves for the momentum parameter.

## Remarks

- The source's default values are a replacement rate of $10^{-4}$, a decay rate of $0.99$ for the running averages and a maturity threshold of $100$ updates (Algorithm 1).
- The outgoing weights of a new unit are set to zero so that its arrival does not change the function the network computes, and the average contribution of a removed unit is transferred to the biases of its consumers so that its removal changes it as little as possible (Section 6).
- The source describes the utility measure as a heuristic and says that it is not a global measure of a unit's usefulness to the network's output (Section 6).
