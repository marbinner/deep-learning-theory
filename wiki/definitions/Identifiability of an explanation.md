---
type: definition
kind: property
summary: A mechanistic interpretability strategy is identifiable when its fixed standards of validity admit a unique explanation, and not identifiable when two incompatible explanations both pass.
source: "[[meloux2025everything]]"
locator: "Section 2.4, 'Explanation Identifiability'"
review: draft
---

**Identifiability of an explanation** is the property of a mechanistic interpretability strategy that, under fixed standards of validity and a fixed explanatory goal and simplification strategy, a single explanation is valid: the strategy is not identifiable if its standards of validity do not discriminate between two incompatible explanations. Two explanations are incompatible when they share the explanatory goal and simplification strategy but posit different computational abstractions, which can happen either because they posit different algorithms for the same behaviour or because the same algorithm is embedded in different subspaces of the network.

```quote
As mentioned in Section 1, we borrow the term of identifiability from the field of statistics (Rothenberg, 1971), defining identifiability of explanation as the property where a unique explanation is valid under fixed standards of validity. An MI strategy is not identifiable if its standards of validity do not discriminate between two incompatible explanations. We define two explanations as incompatible or conflicting if they share the same explanatory goal and simplification strategy, but posit different computational abstractions. In our context, the explanatory goal is fixed: explaining the specific input-output behavior of a trained MLP. The simplification strategy is also fixed, corresponding to one of two predefined strategies to find computational abstractions: the what-then-where or the where-then-what defined above.
```

## Remarks

The paper contrasts this notion with explanatory pluralism in the philosophy of science, and fixes both the goal and the strategy in order to look for conflicting explanations rather than explanations that serve different purposes (Section 2.4). The property concerns a strategy or a criterion, not a particular network: the same network can admit many incompatible explanations under criteria that do not single one out.
