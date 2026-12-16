---
type: assumption
summary: "In a controlled RLVR model, a categorical policy over 300 complete responses has two disjoint sets of correct modes with initial logits above a low-probability background."
axis: architecture
source: "[[li2026preserving]]"
locator: "Section 3"
review: draft
---

The policy is a categorical distribution over 300 response states, each standing for a complete response. Two disjoint subsets of the responses are correct semantic modes; responses in both modes receive reward 1 and the remaining responses receive reward 0. In the controlled model the correct modes start at logit 7 and the background states at logit 2.

```quote
The policy is a categorical distribution over 300 response states, where each state represents a complete response.
Two disjoint subsets of responses represent correct semantic modes, $\mathcal{M}_{1}$ and $\mathcal{M}_{2}$.
Responses in these two modes are assigned a higher initial logit of 7, while all remaining responses are assigned logit 2, producing high-probability correct modes over a low-probability background.
All responses in the two modes receive reward 1, and all remaining responses receive reward 0.
```

## Remarks

- The condition fixes the response space and the modes only; the reward and the on-policy update rule are separate conditions. The source uses this 300-state policy as a controlled discrete analogue of RLVR, not as a language model.
- The number of correct responses varies across the source's experiments; the numbers quoted here are the initial values of Section 3.
