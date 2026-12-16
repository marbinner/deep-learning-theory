---
type: assumption
summary: "The Binary Features models are trained on 256 examples and evaluated and decoded on 512 examples, with five runs per condition."
axis: regime
source: "[[hermann2020what]]"
locator: "Section 4, Binary Features datasets, and Figure 6 caption"
review: draft
---

The models are trained on $256$ examples and evaluated and decoded on $512$ examples, with $5$ runs per condition.

```quote
We trained on 256 examples, and used 512 for evaluation and decoding.
[...]
(5 runs per condition; lines are linear fits.)
```

## Remarks

Feature reliance is assessed on a test set where the other feature is made unpredictive; decoding analyses are performed at the final hidden layer.
