---
type: assumption
summary: "A shared 1,000-prompt pool of 500 MATH-500 problems and 500 problems from the DeepScaleR RL training corpus."
axis: data
source: "[[yang2026when]]"
locator: "Section 3.1"
review: draft
---

The protocol audit uses a shared 1,000-prompt pool consisting of 500 problems from MATH-500 and 500 problems from the DeepScaleR RL training corpus.

```quote
Protocol-audit suite at published 3k–16k token limits. To audit the pass@$k$ crossovers reported in prior work under their native evaluation settings, we first evaluate nine public RLVR checkpoints paired with their exact base models on a shared 1,000-prompt pool comprising 500 problems from MATH-500 (Hendrycks et al., 2021; Lightman et al., 2024) and 500 problems from the DeepScaleR RL training corpus (Luo et al., 2025).
```

## Remarks

- This pool is distinct from the 1,060-problem deduplicated competition benchmark of Section 3.1, which the paper evaluates at a 32,768-token limit ([[yang2026when]], Section 3.1).
