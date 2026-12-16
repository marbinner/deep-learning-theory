---
type: paper
title: "Order parameters and phase transitions of continual learning in deep neural networks"
authors: ["Haozhe Shan", "Qianyi Li", "Haim Sompolinsky"]
year: 2026
venue: "Proceedings of the National Academy of Sciences 123(6), e2501899123"
arxiv: "2407.10315"
doi: 10.1073/pnas.2501899123
summary: Develops a statistical-mechanics theory of continual learning in wide deep networks with shared or task-dedicated readouts, identifying order parameters and phase transitions that predict forgetting and anterograde interference.
review: draft
---

## What it shows

- **Theory for shared and task-specific readouts.** The paper analyzes networks trained sequentially on tasks with an $L_2$ penalty on weight changes, for a shared readout (single-head) and for task-dedicated readouts (multi-head), using a Gibbs formulation and order parameters for task similarity (Sections 2–4).
- **Single-head forgetting.** With a shared readout, short-term forgetting on the first task after learning two tasks is predicted by task conflict measured through relevant-feature and rule similarity, and depth reduces short-term forgetting while affecting long-term forgetting differently (Sections 3.2–3.5).
- **Multi-head regimes.** With task-dedicated readouts, in the strong-penalty limit the theory predicts a fixed-representation regime at network load below one where old-task forgetting is zero, the hidden weights stay fixed and generalization on the new task is mostly finite but diverges as the load approaches one from below; above one it has an overfitting regime with catastrophic anterograde interference that is followed by a generalization regime when task similarity is positive, while when task similarity is negative the overfitting regime persists for all loads above one (Section 4.2, Figure 5).
- **Numerical checks.** The predicted order parameters and phase boundaries are compared with numerical evaluations on target-distractor tasks and benchmark task sequences (Sections 3–4, Figures 3–6).

## Limits

- The analysis makes statistical-mechanics assumptions for wide networks with shared or task-dedicated readouts, without assuming a particular data distribution, and it is not an experiment on language-model fine-tuning or on retraining an output layer from a few examples (Sections 2 and 4).
- The theory studies the effect of an $L_2$ weight-change penalty in its Gibbs formulation, and the paper names weight-specific penalties, task ordering and gating or other task-identity mechanisms as future directions (Section 5, Extensions and Limitations).
