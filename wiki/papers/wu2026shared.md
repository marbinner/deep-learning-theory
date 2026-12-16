---
type: paper
title: "Shared Weights, Selected Computations: How Looped Transformers Route What Each Loop Does"
authors: ["Jiaju Wu", "Yi Hu", "Muhan Zhang"]
year: 2026
arxiv: "2609.39892"
summary: Shows that loops of a weight-tied transformer can advance by different numbers of graph-walk hops, that a learned map steers the next loop by changing the entering state, and that intermediate supervision changes the steerable computations.
review: draft
---

## What it shows

- Studies looped transformers on graph walks and finds that readout trajectories advance by different hop counts across loops, including one, two or irregular numbers of hops per loop (Section 3, Figure 2).
- Trains a linear map `J` on the entering hidden state while keeping the backbone frozen and shows it can redirect the next loop to one-hop or two-hop targets on held-out graphs (Section 4.1, Figure 3).
- Uses attention-pattern patching to identify attention routing as a causal pathway through which the entering state selects the next target (Section 5).
- Trains five matched pairs of ten-node D8L8 graph models that differ only in final-only versus stepwise supervision and reports that supervision changes unsteered behavior and which transitions `J` can steer: one-hop steering is 100% for stepwise and 66.5% for final-only, while two-hop steering is 50.5% for final-only and 13.2% for stepwise (Section 6, Figure 7; Appendix E).
- Reports on Ouro-2.6B that final-only and stepwise supervision also lead to different readout behavior and steering accuracy on antonym cancellation (Section 6).

## Limits

The matched supervision experiment uses five paired seeds of ten-node D8L8 models and adds intermediate losses without normalizing the total loss or gradient scale (Appendix E.1). The source says its mechanism analysis covers selected backbones and graph tasks, and that controller reuse degrades under longer composition (Sections 4.2, 5 and 7).
