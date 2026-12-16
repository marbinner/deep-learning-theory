---
type: paper
title: "Inside the Loop: A Mechanistic Study of Looped Transformers on Permutation Traversal"
authors: ["Magnus Sesodia", "Juil Sock", "Philip Torr", "Christian Schroeder de Witt"]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2610.24135"
summary: Compares looped and untied transformers at matched effective depth on permutation traversal and finds that looped models form an iteration budget-adaptive staircase of intermediate hops.
review: draft
---

## What it shows

- Studies directed permutation traversal (dePo), where a model follows `H` hops of a random cycle from a start node with a known correct node at every hop, and compares looped with untied transformers at matched effective depth (Sections 3.1 and 3.2).
- Reports that identically trained looped models solve the task where untied models of the same effective depth never do at learning rate $10^{-3}$; the untied model succeeds only at a lower learning rate or with auxiliary supervision of intermediate layers (Section 4, Table 1).
- Uses linear probes, the logit lens and activation patching to show that looped models advance through intermediate nodes gradually, forming a staircase that adapts to the iteration budget: about one hop per iteration when iterations suffice and several hops per iteration when the budget is short (Section 5, Figures 4 and 5).
- Reports that untied models that solve the task expose intermediate hops only in late layers unless given intermediate supervision, which gives them a staircase too (Sections 4 and 5).

## Limits

The study covers one synthetic task (dePo) at `N=16` with a `N=32` replication, and probes only selected configurations (Section 6). The source notes that whether the staircase survives on tasks mixing retrieval with computation or natural language is open, and that its models are trained at one fixed budget and no test-time budget extrapolation is tested (Sections 5 and 6). Even the looped model packs several hops per iteration when its budget is shorter than the hop count, so one loop need not equal one algorithmic step.
