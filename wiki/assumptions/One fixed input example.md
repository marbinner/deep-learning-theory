---
type: assumption
summary: The statement is about the prior at one fixed input example, not about the joint prior of the outputs at several inputs or a training set.
axis: data
source: "[[zavatoneveth2021exact]]"
locator: "Section 1"
review: draft
---

The distribution described is the prior of the network's output at a single fixed input $x$, with the weights integrated out. It is a marginal: every other unit's distribution has been integrated out, and no second input and no label enters. The joint prior of the outputs at several inputs, or over a training set, is a different object; [[zavatoneveth2021exact]] say that their method, which relies on the rotational invariance of the prior, does not extend to it, and leave it to future work.

```quote
We only consider the prior for a single input example, not the joint prior over the outputs for multiple input examples, as it can capture many finite-width effects. [...] As our approach relies heavily on rotational invariance, it is unclear how best to generalize these methods to networks with non-zero bias terms, or to the joint prior of the output preactivations for multiple inputs.
```

## Remarks

- For the linear and ReLU networks of the exact-prior results the marginal at one input determines the joint law of the output components at that input, through the radial symmetry of the prior and the fact that the marginal of any subset of the outputs is the full prior of a network with that many outputs (the source's Section 2 and Section 4.1); it says nothing about the joint law at several inputs, which the source leaves open, and for other architectures the symmetry may not be there at all.
- A conditional Gaussian at one input, as in [[Activation with a linear envelope]], is the same kind of statement.
