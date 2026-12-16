---
type: definition
kind: object
axis: [data, target]
summary: A sequence of elements of the alternating group $A_5$, where the label at each position is the cumulative product of the permutations up to that position.
source: "[[merrill2025little]]"
locator: "Section 7"
review: draft
---

The **$A_5$ state-tracking task** takes as input a sequence of elements of $A_5$, the group of even permutations of five elements, and at each token asks for the cumulative product of the permutations up to and including that token. Its target at each position is again an element of $A_5$.

```quote
In early experiments, we found that learning from long $A_{5}$ sequences directly was infeasible for our transformer models.
[...]
In order to make the learning problem feasible, we follow a curriculum training process, first training on $A_{5}$ sequences of length 2, then length 4, and continuing up to some fixed maximum power $2^{i}$.
```

> [!notation]
> - $A_5$ — the alternating group on five elements, the group of even permutations of five elements.

## Remarks

- The source uses the task as a canonical hard regular language recognition testbed, following the task introduced by Merrill et al. (2024) (Section 7).
- In the source's experiment the sequences are up to 1024 tokens long and the model's effective context length is measured as the largest token index at which validation accuracy reaches at least 95% (Section 7).
