---
type: assumption
axis: regime
summary: "The number of nodes in the output layer is large, the regime in which the high-probability bound of Theorem 1 is stated."
source: "[[liang2022mind]]"
locator: "Section 3, Theorem 1"
review: draft
---

The number of nodes in the output layer of the random feedforward layer is large. This is the regime in which [[liang2022mind]] states the high-probability cosine-similarity increase of Theorem 1, with probability at least $1-O(1/m)$. The source gives no explicit lower bound on the number of nodes.

```quote
The following theorem shows that with a high probability cosine similarity increases after one feedforward computation when the number of nodes in the output layer is large.
```

## Remarks

- The source writes the output width as `d_{\mathrm{out}}` and the probability bound as $1-O(1/d_{\mathrm{out}})$; this note writes the width as $m$.
- The statement fixes no threshold for what counts as large; it records the regime the source names for the theorem.
