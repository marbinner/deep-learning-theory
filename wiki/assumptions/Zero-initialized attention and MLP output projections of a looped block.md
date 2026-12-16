---
type: assumption
summary: The attention and MLP output projections of the looped block are zero-initialized and the looped model adds a learnable iteration embedding; the source does not report the initialization of the other parameters.
axis: initialization
source: "[[sesodia2026inside]]"
locator: "Section 3.2 and Appendix A"
review: draft
---

In the looped transformer of the experiment, the attention output projection and the MLP output projection of each sublayer in the shared block are initialized to zero, and the looped model adds a learnable iteration embedding; the source does not report the initialization of the remaining parameters. The untied baseline keeps the default initialization.

```quote
Looped models add the iteration embedding $\tau_{t}$ before each iteration and zero-initialize the attention and MLP output projections of their block (Kohli et al., 2026), while untied models keep the default initialization.
```

## Remarks

- Zero-initializing the output projections makes each block start close to an identity residual map.
- This condition fixes one part of the looped model's initialization; the source does not report the distribution of the remaining parameters.
