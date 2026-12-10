---
type: assumption
summary: The function computed by the network changes during training in the infinite-width limit, so that the parametrization is not one whose logits stay at their initial value.
axis: initialization
source: "[[yang2021feature]]"
locator: "Section 3.2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

An [[abc-parametrization (definition)|abc-parametrization]] is **nontrivial** if the function $f$ that the network computes does change during training in the infinite-width limit: it is not one of those in which $f$ stays at its initial value for every training routine and every input as the width grows.

```quote
Among stable abc-parametrizations, there are also those where $f$ does not change throughout training in the infinite-width limit. We say such parametrizations are trivial.
```

## Remarks

- The source states the condition among stable parametrizations, which is why the two are used together; this note states it for any parametrization.
- Nontrivial stable parametrizations are those on one of two faces of the polyhedron of stable parametrizations, and they are characterized by two equations on the exponents of the output layer (Theorem 3.4). The paper writes `a_l`, `b_l`, `c` and `r` and counts `L` hidden layers; this note writes $\alpha_l$, $\beta_l$ and $\gamma$, and counts $L$ layers including the output layer.
- It is possible for the function to stay fixed while the features change; the condition is about the function alone (Section 3.2).
