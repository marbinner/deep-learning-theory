---
type: paper
title: "Bridging Lottery Ticket and Grokking: Understanding Grokking from Inner Structure of Networks"
authors: [Gouki Minegishi, Yusuke Iwasawa, Yutaka Matsuo]
year: 2023
venue: Transactions on Machine Learning Research
arxiv: "2310.19470"
summary: Shows that a magnitude-pruning mask taken from a network at the onset of grokking, trained from the initialization, removes most of the delay, and that neither the weight norm nor the sparsity of the mask explains it.
review: draft
---

## What it shows

- On modular addition and other grokking tasks with MLPs and a one-layer transformer, a lottery ticket whose mask is taken from the trained network after generalization has begun — `grokked tickets` are the tickets whose mask is taken at a step $t \ge t_{\text{gen}}$ of the dense model's training, and at the paper's default setup these are the masks obtained after 25k epochs — reaches generalization much sooner than the dense model; masks taken before generalization do not (Sections 3.1 and 3.2).
- The ticket reduces the time to generalization $t_{\mathrm{gen}}$ in every setup (Figure 2), the difference $t_{\mathrm{gen}}-t_{\mathrm{mem}}$ and the ratio $t_{\mathrm{gen}}/t_{\mathrm{mem}}$ (Figure 1). The ratio is smallest at a pruning rate of 0.7, and a higher pruning rate delays the time to fit the training set, so the ticket does not speed up the whole of training (Figure 3).
- Neither the weight norm nor the sparsity of the ticket explains the effect: the ticket generalizes much sooner than dense models rescaled to its $L^1$ and $L^2$ norms (Section 4.1), and models pruned at initialization to the same sparsity by GRASP, SNIP or SynFlow do worse than the dense model or, in some cases, worse than random pruning (Section 4.2).
- The Jaccard distance between magnitude-pruning masks at successive epochs spikes exactly when the test accuracy jumps (Section 5.1), and the tickets found this way show periodic weight representations (Section 5.2).

## Limits

The tasks are small algorithmic ones, and the pruning rates and epochs are reported for one family of setups. The source does not study whether a ticket preserves accuracy on inputs longer than those used to find the mask; its measures are training-set fractions and test accuracy on the held-out pairs of the same task. The word "structure" is defined by the paper through the Jaccard distance of masks and through periodicity, not by any length measure.