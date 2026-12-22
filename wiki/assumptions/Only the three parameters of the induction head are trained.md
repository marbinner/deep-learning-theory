---
type: assumption
summary: "All weights of a disentangled two-layer transformer are fixed at zero except three numbers: the strength of the previous-token step, of the matching step, and of the readout of the copied label."
axis: architecture
source: "[[musat2025emergence]]"
locator: "Section 3.4, Assumption 4; mask in Appendix B.2"
review: draft
---

The network is the [[Disentangled two-layer transformer with merged key-query matrices|disentangled two-layer transformer]] with all weights fixed at zero but three numbers, one in each matrix:

- $\alpha$, in the first layer, makes a label attend to the item before it;
- $\beta$, in the second layer, makes the query attend to the label that has picked up the same item;
- $\gamma$, in the readout, writes the label that the second layer has copied.

A position does not attend to itself.

```quote
Only parameters ${\bm{\alpha}}_{3},{\bm{\beta}}_{2},$ and ${\bm{\gamma}}_{3}$ are learnable. [...] We apply a causal mask that prevents a position from attending to itself, which is not a standard practice, but it greatly simplifies the proofs.
```

> [!notation]
> - $\alpha$ — the strength of the previous-token step in the first layer.
> - $\beta$ — the strength of the matching step in the second layer.
> - $\gamma$ — the strength of the readout.

## Remarks

- The three numbers together are an [[Induction head|induction head]].
- The source supports the reduction by simulation: training only these three gives curves close to those of the full network (Figure 5). That is not a proof that the full network has the same formation time.
