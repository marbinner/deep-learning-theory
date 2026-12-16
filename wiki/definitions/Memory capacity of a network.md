---
type: definition
kind: quantity
summary: The largest number of random or generic input-output examples for which some parameters of the network achieve zero training error under the mean squared error.
source: "[[li2022globally]]"
locator: "Section 2, Memory Capacity"
review: draft
---

The **memory capacity** of a network is the largest number of random or generic input-output examples for which there exists a choice of the network's parameters that achieves zero training error, measured by the mean squared error. It is a property of the architecture and is independent of the learning algorithm.

```quote
Memory Capacity: Memory capacity refers to the maximum number
of random (or generic) input-output examples for which there exists
a set of parameters such that the network achieves zero training error
(here we consider the mean squared error, MSE). By definition, it
is irrespective of the learning algorithm.
```

## Remarks

- The quantity has no axis: it is measured in a setup, not a part of one.
- Because the definition requires only that some parameters fit the examples exactly, it bounds what the architecture can interpolate and says nothing about which parameters an optimizer finds.
