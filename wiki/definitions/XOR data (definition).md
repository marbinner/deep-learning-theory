---
type: definition
kind: object
summary: The classification task on the four binary inputs whose label is the exclusive or of the two bits.
axis: [data, target]
source: "[[seilkhan2026comparing]]"
locator: "Section 2.1, 'Why a linear model cannot solve XOR'"
review: draft
---

The **XOR data** is the classification task whose inputs are the four pairs $(0,0)$, $(0,1)$, $(1,0)$ and $(1,1)$, with the label of a pair the exclusive or of its two bits: $(0,0)$ and $(1,1)$ have label $0$, and $(0,1)$ and $(1,0)$ have label $1$.

```quote
Consider the canonical XOR dataset consisting of four input-output pairs:

$$(0,0)\mapsto 0,\quad(0,1)\mapsto 1,\quad(1,0)\mapsto 1,\quad(1,1)\mapsto 0.$$
```

## Remarks

The source calls this the canonical XOR dataset and uses it as the minimal example of a linearly inseparable binary classification task (Section 2.1).
