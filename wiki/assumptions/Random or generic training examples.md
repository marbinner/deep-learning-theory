---
type: assumption
summary: The training examples, inputs and targets together, are random or generic, the class for which the source defines memory capacity.
axis: [data, target]
source: "[[li2022globally]]"
locator: "Section 2, Memory Capacity"
review: draft
---

The training examples, inputs and targets together, are random or generic, the class for which the source defines memory capacity; the source attributes the effective input's independent dimensions to the gating units being shared across layers, not to the genericity of the examples.

```quote
Memory Capacity: Memory capacity refers to the maximum number
of random (or generic) input-output examples for which there exists
a set of parameters such that the network achieves zero training error
(here we consider the mean squared error, MSE). By definition, it
is irrespective of the learning algorithm.
```

## Remarks

- The condition is on the random or generic input-output examples as a whole, so it restricts the target values as well as the inputs. The source defines memory capacity for such examples jointly, not for arbitrary labels on fixed inputs.
- For non-generic examples the capacity count does not apply; for example, with all-zero labels zero effective weights fit any number of examples.
