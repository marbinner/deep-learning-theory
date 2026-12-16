---
type: result
summary: On vision-language pairs from the WIT protocol, calibrated relational structure converges with capacity at both local and global scales while stricter distance agreement weakens the trend.
rigor: empirical
provenance: published
source: "[[you2026converges]]"
locator: "Abstract; Sections 4.2 to 4.5, Figures 2 to 4"
assumes: ["[[WIT image-caption pairs]]"]
shows: ["[[Representational similarity]]"]
supports: ["[[The platonic representation hypothesis (conjecture)]]"]
architectures: ["[[Transformers]]"]
unreported: [objective, target, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

On 204 vision-language model pairs from the 1,024-pair [[WIT image-caption pairs|WIT]] protocol, relational structure measured by mutual $k$-nearest neighbours (local) and by zero-dimensional persistent-homology skeleton overlap, the fraction of shared minimum-spanning-tree edges (global), remains significant for all 204 pairs after aggregation-aware permutation calibration. Within language-model families, calibrated alignment generally increases with capacity, and larger vision models tend to exhibit stronger alignment, for both local and global relational structure; the two scores correlate at Spearman rank correlation $0.968$ across the 204 pairs, so convergence in relational structure is not restricted to local neighbourhoods. Requiring agreement on the distances attached to the selected relations weakens alignment at similar rates at both scales and flattens the capacity-dependent trend; at the strictest tolerance, $89.7\%$ of local alignments remain significant versus $40.2\%$ of global alignments. The same structure-versus-geometry pattern is recovered with a Riemannian metric approximation and in 143 video-text pairs.

```quote
Across vision-language models, relational structure exhibits robust representational convergence at both scales after calibration, whereas increasingly stringent distance agreement substantially weakens alignment and progressively flattens the capacity-dependent trend. We further extend the analysis beyond ambient Euclidean geometry by evaluating distance agreement under a Riemannian metric approximation and recover the same structure-geometry pattern. The pattern is also reproduced in video-text representations. Together, these results show that relational convergence extends beyond local neighborhoods to global spanning structure, whereas metric geometry exhibits substantially weaker convergence.
```

> [!notation]
> - $\tau$ — the tolerance parameter for distance agreement: smaller values require closer agreement between the distances assigned to shared relations.

## Method

The source uses the 1,024 paired image-text samples from WIT and compares 12 language models from the BLOOMZ, OpenLLaMA and LLaMA families with 17 vision transformers from ImageNet-21K, MAE, DINOv2 and CLIP, giving 204 pairs. Local relational structure is mKNN with $k=10$; global relational structure is zero-dimensional persistent-homology skeleton overlap equal to the fraction of shared minimum-spanning-tree edges (Proposition 1). Distance agreement weights each shared relation by an exponential of its logarithmic distance mismatch, with a tolerance parameter $\tau$ taking the values 1, 0.1, 0.01, 0.001 and 0.0001. Every score is the maximum over layer pairs after aggregation-aware permutation calibration with 500 correspondence permutations at significance level 0.05, with Benjamini–Hochberg false-discovery-rate correction. The video-text extension uses 1,024 samples from PVD, VideoMAE plus DINOv2 and CLIP frame baselines, the same 12 language models and Gemma-2-9B-IT, giving 143 pairs; the Riemannian extension keeps the relation supports fixed and changes only the distances.

## Remarks

- This result is evidence for a structural form of the [[The platonic representation hypothesis (conjecture)]] (`supports`): relational structure generally increases with capacity within language-model families and tends to be stronger for larger vision models at both structural scales, but metric geometry is only weakly converged. It does not prove the conjecture or establish that training causes the convergence.
- The source's analysis is limited to zero-dimensional persistent-homology spanning structure, a fixed-relation formulation of metric agreement and a single Riemannian metric approximation ([[you2026converges]], Section 5).
- The paper challenges a local-neighbourhood-only reading of convergence; its result is compatible with the local alignment reported by [[groger2026revisiting]] and extends the convergence to global relational structure.
- The training objectives, targets, initialization, algorithms and scale regimes of the model suite are not reported in a form that fixes conditions here, so those parts are listed as unreported.
