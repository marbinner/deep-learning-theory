---
type: result
summary: A single learned linear map stitches the early layers of one chess model into the late layers of another, and the median stitched hybrid plays close to as well as its weaker parent.
rigor: empirical
provenance: published
source: "[[litman2026all]]"
locator: "Section 5.3, Figures 5 and 6"
assumes: ["[[Chess]]", "[[Trained by human imitation, self-play or distillation]]"]
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, target, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

The early layers of one chess model can be linearly mapped into the late layers of another, and the median stitched hybrid plays close to as well as its weaker parent. The median stitched hybrid loses only 0.05 more points per move than its weaker parent, while feeding the raw board to the late layers loses 0.84 to 1.81 more; most hybrids, 25 of 30, lose more points than their weaker half. The convolutional Leela CNN stitches well into the transformer Leela T82: its early layers into T82's late layers lose 0.19 points per move, about what Leela CNN loses alone (0.20).

```quote
The median hybrid loses only 0.05 more points per move than its weaker parent, while feeding the raw board to the late layers loses 0.84 to 1.81 more (each model's strength alone is in Figure 2). [...] It is very compelling for the Platonic Representation Hypothesis that the convolutional Leela CNN stitches well too: its early layers into T82's late layers lose 0.19 points per move, about what Leela CNN loses alone (0.20; Figure 6).
```

## Method

The map is one linear transformation from the first model's width to the second's, trained by ridge least squares. In the source's own notation, `X` is the first model's activations at the join and `Y` the second model's own activations at its join on the same positions, and the map is `W = (X^⊤X + λI)^(-1) X^⊤Y`, with `λ` the ridge penalty. It is fit on 2,000 positions and played on the other 1,000. The baseline is the raw board, run as if it were a model's early layers, to control for how well the late layers can play from the board alone.

## Remarks

The learned linear map is fit to match activations, not to optimize move quality, so a map trained on moves could only give better hybrids. Most hybrids (25 of 30) lose more points than their weaker half, which shows compatibility rather than equivalence of representations. Searchless is excluded from stitching because it reads the position as 77 text tokens rather than 64 squares and scores one move at a time, so its layers do not align with those of the other models. The hybrids that lose the most all include Leela CNN or DSC; the source suspects this is a limit of using a single linear map between them.
