---
type: paper
title: "A Dominant Diffuse Phase in the Sparse Autoencoder Phase Diagram"
authors: [Alexis D. Plascencia]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.10299"
summary: Runs the MAIS-O43 nested-feature sparse autoencoder experiment and finds a diffuse phase with zero recoveries and zero merges and only occasional splits at the larger dictionary size.
review: draft
---

## What it shows

- Implements the MAIS-O43 protocol: a synthetic superposition with 256 unit true features in 64 dimensions, a tunable fraction of nested parent–child pairs, and a centered ReLU sparse autoencoder trained with an $\ell_1$ penalty and a chosen dictionary size, over a grid of nesting-fraction, penalty and dictionary-size cells (Section 3).
- Defines recovery, merge and split by cosine thresholds on the learned decoder atoms (Definitions 1–3, Section 3), and evaluates 200 fits across ten canonical cells (Section 5, Table 1) and 3,300 fits across the full 165-cell companion grid under a minibatch optimizer (Section 6).
- Finds zero full-dictionary recoveries and zero merges in all canonical and companion fits, and instead a diffuse phase with near-perfect reconstruction, matched-feature fractions at most $0.046$, median best cosines mostly between $0.47$ and $0.73$, and learned codes about 10 to 28 times denser than the ground truth (Sections 5 and 6).
- Reports that dictionary size is the strongest lever in the measured grid: doubling the dictionary size from 256 to 512 at nesting fraction 0.5 and penalty $10^{-3}$ raises the matched-feature fraction from 0.001 to 0.036 and the median best cosine from 0.572 to 0.712, and the size 512 is the only one producing splits (5 of 20 runs; Sections 5 and 6).
- Tests longer training and minibatch training at the peak cell and finds the same diffuse plateau (Section 6, Probes A and B).

## Limits

The experiment trains amortized ReLU sparse autoencoders on a finite synthetic dataset; the paper says the absence of a threshold-defined merge does not show that optimization missed a global minimum of the objective, because the two-feature exact-coding theory concerns a different setting. The recovery criterion requires an injection matching every true feature to an atom above a high cosine threshold, so the results do not rule out partial alignment or feature recovery under other definitions. The companion grid reports all three dictionary sizes (128, 256 and 512); full recovery is structurally impossible at dictionary size 128, so the cells of sizes 256 and 512 are the informative recovery tests.
