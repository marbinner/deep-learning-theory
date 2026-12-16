---
type: assumption
summary: For each class, the distribution of inputs given its label is the same at training time and at test time.
axis: data
source: "[[cao2019learning]]"
locator: "Section 3.1"
review: draft
---

For every class $j$, the class-conditional distribution of inputs is the same at training and test time, $\mathcal{P}_j^{\mathrm{train}}=\mathcal{P}_j^{\mathrm{test}}$. Only the marginal frequencies of the classes may differ between training and test.

```quote
We assume that the class-conditional distribution $\mathcal{P}(x\mid y)$ is the same at training and test time.
```

> [!notation]
> - $\mathcal{P}_j$ — the class-conditional distribution of inputs for class $j$.

## Remarks

This condition is what makes a change in class frequency a change in the mixture weights over fixed class-conditional distributions rather than a change in the classes themselves. It does not fix the class frequencies.
