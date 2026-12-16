---
type: paper
title: "Revisiting the Platonic Representation Hypothesis: An Aristotelian View"
authors: ["Fabian Gröger", "Shuo Wen", "Maria Brbić"]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026"
arxiv: "2602.14486"
summary: "Shows representation similarity scores are confounded by model width and depth, calibrates them by sample permutation, and finds global cross-modal spectral convergence disappears while local neighbourhood alignment persists."
review: draft
---

## What it shows

- Identifies two confounders in representational similarity measurement. The width confounder: for interaction-matrix metrics such as centered kernel alignment, the expected score under independent representations does not vanish and grows with the ratio of embedding dimension to sample size, so wider models appear more aligned (Section 4.1, Proposition 4.1). The depth confounder: taking a maximum over many layer pairs inflates the score even when there is no alignment, and the inflation grows with the number of comparisons (Section 4.2).
- Introduces a permutation-based null-calibration framework: under an exchangeability assumption on the paired samples under the null of independence (Assumption 3.1), the calibrated score compares the observed similarity with its permutation null, controls type-I error (Corollary 5.1), and an aggregation-aware version accounts for selecting the maximum across layers (Section 5.2).
- Applies the calibration to the protocol of [[huh2024platonic]] on $n=1024$ image-caption pairs from [[WIT image-caption pairs|WIT]]: three language-model families and five vision-model families across scales give 204 vision-language pairs (Section 6.3). Uncalibrated global spectral scores (CKA linear/RBF) increase with scale, but the trend disappears after calibration; the Pearson correlation with language-model capability falls from $0.86$ to $0.45$ for linear CKA and from $0.89$ to $0.39$ for Procrustes distance, and other global metrics lose their trend too (Section 6.3 and Section E.8).
- Local neighbourhood metrics retain significant cross-modal alignment after calibration: mKNN stays near a capability correlation of $0.85$ and CKNNA near $0.87$, and a small-bandwidth RBF CKA shows no alignment, indicating agreement on which points are neighbours but not on their distances (Section 6.3 and Section E.10). In the video–language extension with VideoMAE encoders fine-tuned on Kinetics, calibrated CKA also shows no trend with model capacity, while a clear mKNN scaling trend emerges with VideoMAE-Large/Huge; smaller video encoders act as a bottleneck that limits alignment regardless of language-model size, and the paper concludes that local neighbourhood convergence extends to video–language alignment when representations are sufficiently powerful (Section 6.3 and Section E.9).
- Proposes the Aristotelian Representation Hypothesis: representations in neural networks converge to shared local neighbourhood relationships. The authors write that it refines rather than refutes the [[Platonic representation hypothesis]]: global convergence implies local convergence, but not conversely (Section 7).

## Limits

- The authors state that representational similarity has no ground-truth scale, so they report evidence for or against calibrated convergence rather than proving it, and that the guarantees assume exchangeability, which grouped or clustered samples violate (Section 7, "Limitations and outlook").
- The main Platonic reanalysis follows the protocol of [[huh2024platonic]] on a 1,024-pair [[WIT image-caption pairs|WIT]] subset, with three language-model families and five vision-model families, and the video extension uses VideoMAE; the conclusions do not cover all architectures, objectives, datasets or modalities.
- The calibration leaves open why local neighbourhood alignment persists while global geometry does not (Section 7, "Limitations and outlook").
- Raw magnitudes of local and global metrics are not directly comparable, and the paper compares instead how strongly each metric tracks language-model capability before and after calibration (Section 6.3).
