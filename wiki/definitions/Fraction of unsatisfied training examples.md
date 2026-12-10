---
type: definition
kind: quantity
aliases: [fraction of unsatisfied training examples]
summary: The number of training examples the network does not fit with the required margin, divided by the number of parameters.
source: "[[geiger2019jamming]]"
locator: "Section II"
review: draft
---

For a network with $N$ parameters fitting $P$ examples with the [[Hinge loss]], let $N_\Delta$ be the number of **unsatisfied training examples**, those whose overlap $\Delta = \varepsilon - y f$ is positive, that is, those the network does not fit with the margin $\varepsilon$. The **fraction of unsatisfied training examples** is $N_\Delta / N$, the number of unsatisfied examples per parameter. It plays the role that the density of particles plays in the jamming of particles: it is the quantity that jumps discontinuously at the [[Jamming transition in neural networks|jamming transition]].

```quote
Positive $\Delta$’s are associated with unsatisfied patterns — which increase the loss of the system — whereas negative $\Delta$’s correspond to satisfied patterns — which are correctly classified with a margin $\epsilon$ and do not contribute to the loss.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the [[Hinge loss]] asks of every example.

## Remarks

The fraction is zero exactly when the network fits every example with the margin, which is the over-parametrized regime. Near the transition it jumps to a finite value of order one, which is why the source reads it as the density of a packing.
