---
type: assumption
axis: target
summary: "The rate of covert actions, where a model strategically withholds, misrepresents or conceals information users or developers would consider material to their decisions."
source: "[[schoen2025stress]]"
locator: "Section 3.1"
review: draft
---

Covert actions are behaviors where a model strategically withholds, misrepresents or conceals information that users or developers would consider material to their decisions. The covert action rate is the fraction of evaluated trajectories containing such actions.

```quote
We define covert actions as behaviors where AI models strategically withhold, misrepresent, or conceal information that users or developers would consider material to their decisions.
```

## Remarks

- The source uses covert actions as a practical proxy for scheming and does not require intent; the strategic property is often established from actions alone (Section 3.1).
- For its main result the paper manually confirms each covert action using both actions and chain-of-thought, which it describes as conservative (Section 3.4).
