---
type: assumption
summary: The architecture and its Gaussian prior are such that, as the hidden widths grow, the prior over the network's output function tends to a Gaussian process.
axis: architecture
source: "[[zavatoneveth2022representation]]"
locator: "Section 2.2"
review: draft
---

In the limit of [[width to infinity with the sample size fixed]], the feature map of the hidden layers has a well-defined infinite-width limit, and the prior over the network's output function tends to a Gaussian process. For the architecture to meet this condition its prior must be Gaussian, which is [[Gaussian prior on the weights]]; the condition itself is that the architecture and that prior together have a Gaussian process limit.

> [!notation]
> - $\bm{\psi}$ — the feature map of the hidden layers: the map from an input to the activations of the last hidden layer.

```quote
[...] Here, $\bm{\psi}$ can be some combination of fully-connected feedforward networks, convolutional networks, recurrent networks, et cetera; we assume only that it has a well-defined infinite-width limit in the sense of §2.2. [...]

In this limit, for $\bm{\psi}$ built out of compositions of most standard neural network architectures, the prior over function values $\mathbf{f}$ tends to a Gaussian process (GP) [3, 4, 5, 6, 7, 8].
```

## Remarks

- The source assumes this of the feature map $\bm{\psi}$, which contains all the hidden layers, and states the Gaussian process limit for compositions of most standard architectures (Section 2.2). An architecture whose infinite-width limit is not a Gaussian process does not meet the condition.
- The condition is what lets the posterior over functions tend weakly to the posterior of the limiting Gaussian process, which Conjecture 1 relies on; the source states both limits in Section 2.2.
- It is not the [[Width to infinity with the sample size fixed]] regime: the regime says how the widths grow, while this condition says that in that regime the prior over functions has a Gaussian process limit. The two are named separately because a network can have infinitely wide hidden layers whose prior does not tend to a Gaussian process.