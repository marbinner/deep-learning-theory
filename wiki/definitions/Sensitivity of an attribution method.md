---
type: definition
kind: property
summary: The property of an attribution method that a feature differing between the input and the baseline gets a non-zero attribution whenever the two predictions differ.
source: "[[sundararajan2017axiomatic]]"
locator: "Section 2.1"
review: draft
---

An attribution method satisfies **sensitivity** if, for every input $x$ and baseline $x'$ that differ in one feature and for which $f(x)\neq f(x')$, the differing feature receives a non-zero [[Attribution of a prediction|attribution]].

```quote
An attribution method satisfies Sensitivity(a) if for every input and baseline that differ in one feature but have different predictions then the differing feature should be given a non-zero attribution.
```

## Remarks

- The source calls the property Sensitivity(a), and adds a part (b), which it also calls Dummy: a feature on which the function does not depend receives zero attribution.
- The property is about one pair of inputs at a time. It says nothing about the size of a non-zero attribution, and nothing about features that do not differ between the input and the baseline.
