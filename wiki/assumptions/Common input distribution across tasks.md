---
type: assumption
summary: The training tasks and the new task draw their inputs from one common distribution.
axis: data
source: "[[tripuraneni2020theory]]"
locator: "Section 2.1"
review: draft
---

Every task, the $T_{\mathrm{n}}$ training tasks and the new task, draws its inputs independently from one common distribution $\mathcal{D}$.

```quote
Note that we assume that the marginal distribution over $\mathcal{X}$—$\mathbb{P}_{\mathbf{x}}$—is common amongst all the tasks.
```

> [!notation]
> - $T_{\mathrm{n}}$ — the number of training tasks.

## Remarks

- The source writes this distribution as `\mathbb{P}_x`. This note writes it $\mathcal{D}$, the wiki's symbol for the distribution of the data.
- Only the inputs are shared. The labels of task $j$ come from the task function $f_j$ applied to the representation, as the next condition says.