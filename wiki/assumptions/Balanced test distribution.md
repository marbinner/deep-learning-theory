---
type: assumption
summary: The test distribution draws a class uniformly from the c classes and then draws an input from that class's conditional distribution.
axis: data
source: "[[cao2019learning]]"
locator: "Section 3.1"
review: draft
---

The test distribution $\mathcal{P}_{\mathrm{bal}}$ first draws a class uniformly from $\{1,\ldots,c\}$ and then draws an input $x$ from the class-conditional distribution $\mathcal{P}_j=\mathcal{P}(x\mid y=j)$. Thus every class has the same test frequency whatever its training frequency.

```quote
We will use $\mathcal{P}_{\textup{bal}}$ to denote the balanced test distribution which first samples a class uniformly and then samples data from $\mathcal{P}_{j}$.
```

> [!notation]
> - $c$ — the number of classes.
> - $\mathcal{P}_{\mathrm{bal}}$ — the balanced test distribution over inputs and labels. The source writes it `$\mathcal{P}_{\textup{bal}}$`.
> - $\mathcal{P}_j$ — the class-conditional distribution of inputs for class $j$. The source writes it `$\mathcal{P}_{j}$`.

## Remarks

This condition restricts only the test class frequencies. It does not require the training set to be balanced, and it says nothing about the shape of the class-conditional input distributions.
