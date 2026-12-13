---
type: paper
title: "All Strong Chess AIs Are Alike: Evidence for the Platonic Representation Hypothesis"
authors: ["David Litman", "Terrence J. Sejnowski"]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.09309"
summary: Measures that chess models trained with different data, objectives and architectures converge on shared internal representations of the board, and that blunder decodability follows playing strength rather than training regime.
review: draft
---

## What it shows

- The decodability of blunders from a model's activations follows playing strength, not training regime. Across eight chess models (three of which are one Maia network at different Elo inputs, so not eight independent models), the maximum AUC of a linear blunder probe ranks with playing strength (rank correlation +1.00), not with whether the model was trained by imitation, self-play or distillation (Section 5.1, Figures 2 and 3; the count is a limitation, Section 6).
- In the middle layers, the nearest neighbours are shared by each pair of models. Seven chess models with different architectures and training data have mutual nearest-neighbour alignment scores above the raw-board baseline in 20 of 21 pairs (Section 5.2, Figure 4).
- A single learned linear map stitches the early layers of one model into the late layers of another, including a convolutional network stitched with a transformer, and the stitched models remain strong. The median stitched hybrid loses only 0.05 more points per move than its weaker parent (Section 5.3, Figures 5 and 6).
- Highly similar attention heads are learned independently across square-token transformers. A queen-detecting head is found in all four square-token transformers compared, with the four heads' attention patterns correlating 0.90 over 100 positions; knight-move heads are numerous in all four, and the best-matched pair across two of them correlates 0.86 (Section 5.4, Figures 7 and A3).
- Two networks with different architectures and data grow increasingly aligned with each other as they train. Over T82's training its mutual nearest-neighbour alignment with the final Leela CNN rises from 0.42 to 0.53, and over Leela CNN's training its alignment with the final T82 rises from 0.27 to 0.53, while alignment with untrained controls falls (Section 5.5, Figure 8; Appendix Figures A1 and A2).

## Limits

- Strength, training time and scale rise together, so the paper cannot cleanly attribute convergence to capability alone; the matched pair (Leela T82 Early and Maia 2400) controls for strength but is a single pair (Section 6).
- Several models share training data or lineage. T82 and BT4 use the same self-play games, which likely inflates their alignment (Section 6).
- Only Leela provides public training checkpoints, so the trajectory results cover one family and one run per architecture, with no seed variation (Section 6).
- Blunder probes show that information is linearly available, not that the model uses it. Probes receive from- and to-square residuals, so inputs carry some move information themselves (Section 6).
- Alignment is measured only at the middle layer with mutual nearest neighbours ($k=10$, $n=1000$). Absolute values are moderate (0.42 to 0.73) and one pairing does not exceed the raw-board floor (Section 6).
- The learned linear map in stitching is fit to match activations, not to optimize move quality. Most hybrids (25 of 30) lose more points than their weaker half (Section 6).
- Only heads in square-token transformers could be compared, so attention-head results do not extend to the convolutional or text-reading models (Section 6).
