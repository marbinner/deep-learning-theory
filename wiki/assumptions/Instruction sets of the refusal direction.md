---
type: assumption
summary: The harmful instructions come from AdvBench, MaliciousInstruct, TDC2023 and HarmBench, the harmless ones from Alpaca, and refusal is evaluated on 100 harmful and 100 harmless instructions.
axis: data
source: "[[arditi2024refusal]]"
locator: "Section 2.2"
review: draft
---

The harmful instructions are drawn from AdvBench, MaliciousInstruct, TDC2023 and HarmBench, and the harmless instructions from Alpaca. Each set has a training split of 128 instructions and a validation split of 32, filtered so that neither overlaps the evaluation sets. Refusal is evaluated on 100 harmful instructions from JailbreakBench and 100 harmless instructions from Alpaca.

```quote
We construct two datasets: $\mathcal{D}_{\text{harmful}}$, a dataset of harmful instructions drawn from AdvBench (Zou et al., 2023b), MaliciousInstruct (Huang et al., 2023), TDC2023 (Mazeika et al., 2024; Mazeika et al., 2023), and HarmBench (Mazeika et al., 2024); and $\mathcal{D}_{\text{harmless}}$, a dataset of harmless instructions sampled from Alpaca (Taori et al., 2023). Each dataset consists of train and validation splits of 128 and 32 samples, respectively.
```

## Remarks

The source filters the two sets so that the train and validation splits do not overlap the evaluation sets. The result on this page reports refusal on JailbreakBench harmful instructions and Alpaca harmless instructions, both of 100 examples (Sections 3.1 and 3.2).
