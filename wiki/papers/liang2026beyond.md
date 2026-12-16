---
type: paper
title: "Beyond the Training Horizon: Mechanisms and Limits of Length Generalization in Looped Transformers"
authors: ["Jia Liang", "Xi Jin", "Liangming Pan"]
year: 2026
arxiv: "2609.33144"
summary: Compares matched-recurrence and decoupled-recurrence looped transformers under final-answer supervision, finds distinct length-generalizing mechanisms, and locates their degradation at extreme depth.
review: draft
---

## What it shows

- Compares two looped transformer configurations under final-answer-only supervision on polynomial iteration, finite-state composition and knowledge-graph traversal, with ground-truth intermediate states available only for analysis (Sections 3.1 and 3.2, Appendix A).
- Finds that MR-Loop (matched recurrence, input injection) maintains an intermediate state at a fixed readout position while advancing relation selection through adjacent-token interactions and a transferable progress cue, whereas DR-Loop (decoupled recurrence, no reinjection) propagates intermediate states across positions as an advancing computational frontier (Sections 4.1 and 4.2).
- Identifies computational-status directions (live versus consumed and fresh versus aged) that control whether represented content can participate in later computation, including beyond the training horizon (Section 4.3).
- Reports that both mechanisms fail at extreme depth through degradation of the states that support recurrent computation and limited self-correction, with local errors persisting and compounding (Section 5).
- Reports that successful length generalization need not imply faithful step-by-step intermediate-state recovery, and that both models can exploit task-specific compressibility (Section 6, Appendix H).

## Limits

The two configurations differ not only in recurrence scheduling but also in input reinjection, normalization, masking and readout, so the mechanistic comparison is between complete training configurations rather than a controlled ablation (Section 3.1, Appendix A.3). The failure analysis and faithfulness results are mainly on knowledge-graph checkpoints with additional task configurations in the appendices; no optimizer, stopping or initialization details are reported in the main text. No theory is given for the limits.
