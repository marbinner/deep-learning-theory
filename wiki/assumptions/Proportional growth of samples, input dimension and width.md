---
type: assumption
aliases: [Proportional scaling of samples, input dimension and width]
summary: The sample size, the input dimension and the network width all grow to infinity together at fixed positive ratios.
axis: regime
source: "[[moniri2023theory]]"
locator: "Condition 2.1"
implies: ["[[Proportional growth of the sample and the input dimension]]"]
review: draft
---

The sample size $n$, the input dimension $d$ and the width $m$ of the hidden layer all tend to infinity together, with $d/n$ and $d/m$ converging to positive finite constants.

```quote
We assume that the sample size $n$, dimension $d$, and width of hidden layer $N$ all tend to infinity with

$\displaystyle d/n\to\phi>0,\quad\text{ and }\quad d/N\to\psi>0.$
```

## Remarks

- The source writes the width as `N`; this note writes $m$, the wiki's symbol for the width.
- The condition says only which sizes grow and at what relative rates. It says nothing about the data, the target or the training rule.
