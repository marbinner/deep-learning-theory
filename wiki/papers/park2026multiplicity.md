---
type: paper
title: "Beyond Multiplicity Correction: Sharp Retrieval Thresholds for Attention with Correlated Distractors"
authors: ["Heehyun Park"]
year: 2026
venue: arXiv preprint
arxiv: "2610.34682"
summary: "In a planted retrieval model with exponentially many correlated Gaussian distractors, count correction and averaging of scores before exponentiation have different sharp retrieval thresholds."
review: draft
---

## What it shows

- In a planted retrieval model with exponentially many Gaussian distractors organized into supplied clusters whose number and size both grow exponentially with the dimension, the normalized distractor log-partition function converges to an explicit two-level free energy, and the attention mass of the planted item tends to one or zero according as the planted signal is above or below the free energy divided by the inverse temperature (Theorem 1).
- Gaussian interpolation at fixed token count shows that increasing the positive within-cluster correlation lowers the expected distractor log-partition function, unlike adding duplicates, which raises it (Theorem 2).
- Count correction, which subtracts the log cluster size from the pre-softmax scores, has a sharp signal threshold that no choice of the inverse temperature after observing the scores can lower: it needs the planted signal to be at least the square root of twice the exponential growth rate of the number of clusters, and this threshold is attained at one fixed choice of the inverse temperature (Theorem 3).
- Averaging the scores within each cluster before exponentiation suppresses the token-specific noise that count correction keeps, and its optimal threshold is the strictly smaller one given by the same formula with the growth rate multiplied by the within-cluster correlation; on the interval between the two thresholds, averaging retrieves and count correction fails even with an adaptive temperature (Theorem 5).
- The separation survives when exponentially many singleton distractors hide the planted item among groups of equal size, so group size alone does not identify the target (Corollary 6).
- The comparison extends to any fixed finite hierarchy of Gaussian levels (Theorem 16) and to centered independent increments with finite exponential moments and steep cumulants (Theorem 18); a finite-array entropy identity (Proposition 15) characterizes the best count-correction temperature as the point where the attention entropy reaches the log cluster size.
- A frozen-encoder experiment on BANKING77 with all-MiniLM-L6-v2 sentence scores illustrates both sides: with eight same-intent distractor keys, averaging attains mean relevant value mass $0.440$ against $0.342$ for count correction, while averaging collapses to $0.005$ when a relevant group mixes relevant and irrelevant keys (Table 1). The paper says this is an illustration, not a test of the Gaussian asymptotic model.

> [!notation]
> - $\alpha_{1}$ — the exponential growth rate of the number of clusters, as in [[Gaussian distractor scores in supplied clusters]].
> - $\rho$ — the correlation between the scores of two tokens of the same cluster, as in [[Gaussian distractor scores in supplied clusters]].

## Limits

- The theory assumes exponentially many distractors, groups supplied from outside, and a singleton planted item; the exact phase diagram assumes Gaussian scores, and the non-Gaussian extension still requires centered, nondegenerate independent increments with finite exponential moments on all of the reals (Section 8, "What remains outside the theory").
- The temperature scaling differs from conventional fixed scaled-dot-product attention: the inverse temperature equals the sharpening factor divided by the square root of the dimension, so a fixed inverse temperature corresponds to a sharpening factor that grows with the dimension (Section 2).
- The sentence experiment uses bounded cosine scores and label-supplied groups; it does not validate the asymptotic assumptions or any grouping algorithm, and a label-aware oracle that selects the count-correction temperature per query attains $0.511$ against $0.440$ for averaging, so the experiment "does not establish the theorem's all-temperature separation for these sentence scores" (Section 8).
- The free energy and concentration transitions come from classical random energy model and generalized random energy model calculations; the source says so and provides self-contained proofs (Section 1).