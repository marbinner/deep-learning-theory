---
type: paper
title: "Progress measures for grokking via mechanistic interpretability"
authors: [Neel Nanda, Lawrence Chan, Tom Lieberum, Jess Smith, Jacob Steinhardt]
year: 2023
venue: "arXiv preprint"
arxiv: "2301.05217"
doi: 10.48550/arXiv.2301.05217
summary: Reverse-engineers the Fourier multiplication circuit learned by a small transformer on modular addition, defines progress measures, and splits grokking into memorization, circuit formation and cleanup.
review: draft
---

## What it shows

- A one-layer transformer trained with weight decay on addition modulo 113, using 30% of all input pairs, first reaches perfect training accuracy and then, after roughly 10,000 epochs, rises to near-perfect test accuracy. Grokking occurs across seeds in this setting (Section 3 and Figure 2).
- The network computes addition by mapping each input to sines and cosines at a few key frequencies, combining them with trigonometric identities, and reading out a score for each candidate sum. The paper calls this algorithm Fourier multiplication and supports it with weight and activation analysis and with ablations of individual frequencies (Sections 3.1 and 4).
- Two progress measures, the restricted loss (keeping only the key frequencies) and the excluded loss (removing only the key frequencies), change smoothly before test accuracy jumps. Together with the sparsity of the weights in the Fourier basis and the squared weight norm, they divide training into three phases: memorization, circuit formation and cleanup (Sections 5.1 and 5.2).
- The generalizing circuit is formed well before the test loss drops; the drop happens during cleanup, when weight decay removes the memorizing component (Section 5.2).
- Removing weight decay prevents grokking in the mainline setting, while dropout at rate 0.2 or 0.5 can induce it and $\ell_1$ regularization does not in the runs reported (Section 5.3 and Appendix D.1).
- Grokking also occurs for a two-layer transformer, for other prime moduli and for several other algorithmic tasks, though the timing and sharpness change, and sufficiently much data removes the delay (Appendix C.2 and D.3).

## Limits

The mechanistic account is specific to modular addition and required manual reverse engineering; the authors say the progress measures are task-specific and do not give a general way to predict when the transition will happen (Section 6). The paper is an arXiv preprint with no journal reference in its record. Its phase boundaries are read from one mainline run and checked on a handful of others, not derived from a theorem.
