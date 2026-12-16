---
type: assumption
summary: "In the controlled response policy, responses in two correct modes start at logit 7 and all remaining responses at logit 2."
axis: initialization
source: "[[li2026preserving]]"
locator: "Section 3"
review: draft
---

The controlled policy is a categorical distribution over 300 complete-response states. Responses in the two disjoint correct modes receive initial logit 7, while all remaining responses receive logit 2, producing high-probability correct modes over a low-probability background.

```quote
The policy is a categorical distribution over 300 response states, where each state represents a complete response.
Two disjoint subsets of responses represent correct semantic modes, $\mathcal{M}_{1}$ and $\mathcal{M}_{2}$.
Responses in these two modes are assigned a higher initial logit of 7, while all remaining responses are assigned logit 2, producing high-probability correct modes over a low-probability background.
```

## Remarks

- The initial logits are part of the controlled model of Section 3; the sizes of the modes and their symmetry are varied in the experiments of Sections 3.1–3.2.
