---
type: result
summary: On the 1,024-pair WIT protocol, permutation null-calibration removes the scale trend of global spectral cross-modal alignment but leaves local neighbourhood alignment significant.
rigor: empirical
provenance: published
source: "[[groger2026revisiting]]"
locator: "Section 6.3, Figure 5; Section 7"
assumes: ["[[WIT image-caption pairs]]"]
architectures: ["[[Transformers]]"]
unreported: [objective, target, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

On the Platonic Representation Hypothesis protocol with $1{,}024$ image-caption pairs from [[WIT image-caption pairs|WIT]], across $204$ pairs of language and vision models from three language-model families and five vision-model families at multiple scales, the uncalibrated global spectral scores (linear and RBF [[Centered kernel alignment (definition)|centered kernel alignment]]) increase with model scale. After permutation null-calibration this trend disappears: calibrated CKA shows no systematic increase with model size, and the correlation with language-model capability falls from $0.86$ to $0.45$ for linear CKA and from $0.89$ to $0.39$ for Procrustes distance. Local neighbourhood alignment remains strong after calibration: mutual $k$-nearest neighbours and CKNNA retain significant cross-modal alignment, and their capability correlations stay near $0.85$ and $0.87$. In the video–language extension with VideoMAE encoders fine-tuned on Kinetics, calibrated CKA shows no trend with model capacity, while a clear local mKNN scaling trend emerges with VideoMAE-Large and VideoMAE-Huge; smaller video encoders act as a bottleneck, limiting alignment regardless of language-model size. The authors read this as support for the Aristotelian Representation Hypothesis, that models converge to shared local neighbourhood relationships, and say it refines rather than refutes the Platonic hypothesis.

```quote
However, this trend disappears after our calibration (solid lines): calibrated CKA shows no systematic increase with model size. This indicates that global convergence in uncalibrated CKA is largely attributable to width and depth confounders rather than a genuine increase in representational similarity. [...] In contrast, for the local similarity, evidence of cross-modal convergence remains strong for neighborhood-based metrics even under our calibration (Figure 5b). [...] After calibration this correlation collapses for global metrics (for linear CKA it falls from $0.86$ to $0.45$, and for Procrustes distance from $0.89$ to $0.39$) but is essentially unchanged for local ones (mKNN stays near $0.85$ and CKNNA near $0.87$). [...] To test whether these findings generalize beyond images and text, we extend our analysis to video–language alignment following Zhu et al. (2026). We compare video encoders (VideoMAE small/base/large/huge, fine-tuned on Kinetics) against the same language model families. Consistent with our previous findings, the global similarity (CKA) shows no trend with model capacity (Figure 7). In contrast, for local similarity (mKNN), a clear scaling trend emerges with VideoMAE-Large/Huge, whereas smaller video encoders appear to act as a bottleneck, limiting alignment regardless of language model size.
```

## Method

The source follows the Platonic Representation Hypothesis protocol: language models come from the BLOOM, OpenLLaMA and LLaMA families and vision models from the ImageNet-21K, MAE, DINOv2, CLIP and CLIP-finetuned families, with class-token features for vision and mean-pooled features for language; there are 204 vision-language pairs whose ratio of representation dimension to sample size spans 0.19 to 8. For each pair the source computes layer-wise similarity and reports the maximum over layer pairs. It compares global spectral metrics (linear and RBF CKA, SVCCA, the RV coefficient and Procrustes distance) with local neighbourhood metrics (mKNN, cycle-$k$NN and CKNNA, with $k=10$). The permutation null-calibration of the source permutes sample correspondences to cancel the width and depth confounders, and the source applies Benjamini–Hochberg correction across model pairs. The reported capability correlation is the Pearson correlation of a metric's score with language-model capability; for Procrustes distance and other global metrics the source reports the loss of trend in Section E.8.

## Remarks

- This measurement disagrees with the picture of cross-modal convergence measured by global spectral similarity, but it does not refute the [[The platonic representation hypothesis (conjecture)]]: the source says the Aristotelian hypothesis refines rather than refutes the Platonic one, and finds little evidence for global convergence only in the setting considered. No `supports` or `contradicts` relation is recorded.
- The authors state that representational similarity has no ground-truth scale, so they report presence or absence of calibrated evidence rather than proving convergence, and that the guarantees assume exchangeability, which grouped or clustered samples violate ([[groger2026revisiting]], Section 7).
- The empirical scope is the Huh protocol on 1,024 WIT pairs with the stated model families, plus video-language with VideoMAE; the paper does not report the training objectives, targets, initialization, algorithms or scale regimes of the model suite in a form that fixes conditions here, so those parts are listed as unreported.
