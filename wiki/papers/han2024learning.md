---
type: paper
title: "Learning to Rematch Mismatched Pairs for Robust Cross-Modal Retrieval"
authors: ["Haochen Han", "Qinghua Zheng", "Guang Dai", "Minnan Luo", "Jingdong Wang"]
year: 2024
venue: "IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR) 2024"
arxiv: "2403.05105"
summary: An optimal-transport framework that identifies mismatched pairs by their early-training loss and rematches them to recover their semantic signal, improving cross-modal retrieval against partially mismatched pairs.
review: draft
---

## What it shows

- A framework that splits the training set into matched and mismatched subsets by the memorization effect — mismatched pairs have higher loss early in training — and rematches the mismatched subset by an optimal-transport plan to generate refined alignments (Section 4).
- A self-supervised cost function that learns the transport cost from an explicit similarity-cost mapping relation, to avoid the cycle of self-reinforcing errors of feature-driven costs (Section 4.1).
- A partial optimal-transport formulation that restricts the transport among false positives, solved by the Sinkhorn algorithm at cheap computational overhead (Section 4.2).
- Experiments on three benchmarks showing the method significantly improves the robustness of existing cross-modal retrieval models against partially mismatched pairs (Section 5).

> [!notation]
> - $D_{\mathrm{match}}$ — the matched subset of the training data.
> - $D_{\mathrm{mis}}$ — the mismatched subset: the training data minus the matched subset. The source writes them `D_m` and `D` with a tilde.

## Limits

- The source states the mismatching rates it trains and tests on — 0.2 to 0.8 on synthesized false-positive pairs, and about 3% to 20% on the web-collected CC152K — but no fraction at which training fails, and gives no theoretical guarantee; the improvement is empirical.
- The mismatched pairs are identified by an estimated loss distribution, so the quality of the split depends on the model and the training stage.
- The source does not consider the case of mismatched pairs that share a coarse category with their anchor.