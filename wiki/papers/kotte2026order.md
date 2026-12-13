---
type: paper
title: "Order, Exposure, or Support? Disentangling Curriculum Effects on Grokking"
authors: [Varun Kotte]
year: 2026
venue: arXiv preprint
arxiv: "2612.13412"
summary: Separates the order, the exposure and the recent support of a training stream on six algorithmic tasks, and finds that a difficulty sort delays the grokking transition at fixed exposure, undoable by replay from the whole training set.
review: draft
---

## What it shows

- Defines exposure, order at a resolution and windowed support of a training stream as functions of the training step, and varies each of the three separately on six algorithmic tasks with small transformers trained by AdamW (Section 2).
- Reports that with every example's exposure held equal, a global difficulty sort still blocks the transition within the step budget on four of the six tasks and delays it $7.5\times$ to $61\times$ on the other two ([[A difficulty sort blocks grokking at fixed exposure]], Section 5.1, Table 1).
- Reports that when every epoch is one full pass over the data, sorting within each epoch costs at most $1.9\times$ with the main difficulty keys ([[A curriculum applied within epochs costs little on six algorithmic tasks]], Section 5.2, Table 2; sorting the greatest common divisor task by its label is the exception).
- Reports a dose response in the length of the sorted stretches at fixed exposure: on modular addition the delay sets in at stretches of about 22 steps, a length that Adam's momentum timescale does not move and stronger weight decay shortens ([[The delay of a difficulty sort grows with the length of the sorted stretches]], Section 5.3, Table 3).
- Reports that small random subsets held long enough delay the transition, difficulty-selected subsets of the same size, dwell and repetition delay it more, and replaying examples from the whole training set restores the transition early while replay of seen examples restores it only late ([[Random and difficulty-selected subsets delay the transition, and replay from the whole training set restores it early]], Sections 5.4 and 5.5).
- Reports that the difficulty bias of the recent data stream ranks the transition times of held-out schemes, with a concordance of $0.65$ over the weight-decay window named before the runs and $0.72$ over an epoch, better than the length of the longest sorted stretch or the gradient statistics (Section 5.7), and reads the results as consistent with curricula acting on grokking through the support they create (Section 7).

## Limits

The controlled results use small transformers trained from scratch on algorithmic tasks, and grokking in the strict sense occurs only in Group A of the six tasks and there only mildly (Section 6, Limitations 3 and 4). Cells have three or five seeds, onsets are read on grids, and a longer budget cannot exclude a later transition (Limitations 1 and 6). The support account is an account of the data stream, not of the mechanism inside the model, and no model-internal mechanism is measured (Section 6).
