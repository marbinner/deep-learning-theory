---
type: definition
kind: property
summary: The property of an attribution method that its attributions add up to the difference between the prediction at the input and the prediction at the baseline.
source: "[[sundararajan2017axiomatic]]"
locator: "Section 3, Completeness"
review: draft
---

An attribution method satisfies **completeness** if the entries of the [[Attribution of a prediction|attribution]] $A(x,x')$ of a function $f$ add up to the difference between the prediction at the input and the prediction at the baseline:

$$\sum_{i=1}^{d} a_i = f(x)-f(x').$$

```quote
Integrated gradients satisfy an axiom called completeness that the attributions add up to the difference between the output of $F$ at the input $x$ and the baseline $x^{\prime}$.
```

## Remarks

- Completeness is a property of a method at one input and one baseline. A method can be complete for one baseline and not for another, and the baseline therefore has to be named with the property.
- The source notes that DeepLift and layer-wise relevance propagation also aim at completeness, and that completeness implies [[Sensitivity of an attribution method|sensitivity]]: if the input and the baseline differ in one feature, the sum has one non-zero term.
