---
type: assumption
summary: The labels are given by a target function that the hypothesis class contains, so perfect predictions are possible.
axis: target
source: "[[livni2014computational]]"
locator: "Section 3"
review: draft
---

There is a target $f^\star$ in the hypothesis class $H$ whose predictions are exactly the labels, so the learning problem is realizable and the only obstacle is computation, not noise or misspecification.

```quote
While we focus on the realizable case (i.e., there exists $f^{*}\in H$ that provides perfect predictions), with a fixed accuracy ($\epsilon$) and confidence ($\delta$), since we are dealing with hardness results, the results trivially apply to the agnostic case and to learning with arbitrarily small accuracy and confidence parameters.
```

## Remarks

- The source notes that a hardness result for the realizable case also holds in the agnostic case, because an algorithm that succeeds agnostically would succeed on the realizable distributions too.
- This condition says nothing about label noise; it excludes it, since the labels are exactly the target's values.
