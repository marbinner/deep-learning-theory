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
- The reduction is in the ratio $t_{\mathrm{gen}}/t_{\mathrm{mem}}$ and not in the total time: at a pruning rate of 0.7 the ratio is smallest, and the time to fit the training set is delayed, not advanced (Figure 3).
- Neither the weight norm nor the sparsity of the ticket explains the effect: dense models rescaled to the ticket's $L^1$ and $L^2$ norms, and models pruned at initialization by GRASP, SNIP, SynFlow or at random to the same sparsity, all do worse than the dense model or worse than random pruning (Sections 4.1 and 4.2).
- The Jaccard distance between magnitude-pruning masks at successive epochs spikes exactly when the test accuracy jumps (Section 5.1), and the tickets found this way show periodic weight representations (Section 5.2).

## Limits

The tasks are small algorithmic ones, and the pruning rates and epochs are reported for one family of setups. The source does not study whether a ticket preserves accuracy on inputs longer than those used to find the mask; its measures are training-set fractions and test accuracy on the held-out pairs of the same task. The word "structure" is defined by the paper through the Jaccard distance of masks and through periodicity, not by any length measure.