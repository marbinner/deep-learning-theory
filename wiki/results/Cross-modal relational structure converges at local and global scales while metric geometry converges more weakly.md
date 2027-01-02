---
type: result
summary: On vision-language pairs from the WIT protocol, calibrated relational structure converges with capacity at both local and global scales while stricter distance agreement weakens the trend.
rigor: empirical
provenance: published
source: "[[you2026converges]]"
locator: "Abstract, Sections 3.2 to 3.4 and 4.1 to 4.5, Figures 2 and 4, Tables 1 and 2"
assumes: ["[[WIT image-caption pairs]]"]
shows: ["[[Representational similarity]]"]
supports: ["[[The platonic representation hypothesis (conjecture)]]"]
architectures: ["[[Transformers]]"]
unreported: [objective, target, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

On 204 vision-language model pairs from the 1,024-pair [[WIT image-caption pairs|WIT]] protocol, relational structure measured by mutual $k$-nearest neighbours (local) and by zero-dimensional persistent-homology skeleton overlap, the fraction of shared minimum-spanning-tree edges (global), remains significant for all 204 pairs after aggregation-aware permutation calibration. Within language-model families, calibrated alignment generally increases with capacity, and larger vision models tend to exhibit stronger alignment, for both local and global relational structure. The Spearman rank correlation between the two scores is $0.968$ across the 204 pairs. Requiring agreement on the distances attached to the selected relations weakens alignment at both scales and flattens the capacity-dependent trend. At the strictest tolerance, $89.7\%$ of local alignments remain significant versus $40.2\%$ of global alignments. The same structure-versus-geometry pattern is recovered with a Riemannian metric approximation and in 143 video-text pairs.

```quote
[...] relational structure exhibits robust representational convergence at both scales after calibration, whereas increasingly stringent distance agreement substantially weakens alignment and progressively flattens the capacity-dependent trend.
```

> [!notation]
> - $\tau$ — the tolerance parameter for distance agreement: smaller values require closer agreement between the distances assigned to shared relations.

## Method

The source uses the 1,024 paired image-text samples from WIT and compares 12 language models from the BLOOMZ, OpenLLaMA and LLaMA families with 17 vision transformers from ImageNet-21K, MAE, DINOv2 and CLIP, giving 204 pairs. The local measure is mutual $k$-nearest-neighbour overlap with $k=10$. The global measure is the fraction of edges shared by the two minimum spanning trees, using a fixed rule to break ties (Proposition 1).

The authors divide distances in each representation by the 90th percentile of its positive pairwise distances. They weight each shared relation by the exponential of the negative absolute difference between its two log distances divided by the tolerance $\tau$. They test tolerances of 1, 0.1, 0.01, 0.001 and 0.0001 (Eq. 3 and Section 4.1).

For each model pair, the authors take the maximum score over layer pairs. They repeat this step for each of 500 permutations of the sample correspondence and use the resulting maxima to calibrate the observed maximum (Eqs. 9 and 10). They apply the Benjamini–Hochberg correction across model pairs at a false discovery rate of 0.05, separately for each measure and tolerance (Appendix B.2).

The video-text extension uses 1,024 samples from PVD, VideoMAE plus DINOv2 and CLIP frame baselines, the same 12 language models and Gemma-2-9B-IT, giving 143 pairs. The Riemannian extension keeps the relation supports fixed and changes only the distances.

## Remarks

- This result is evidence for a structural form of the [[The platonic representation hypothesis (conjecture)]] (`supports`): relational structure generally increases with capacity within language-model families and tends to be stronger for larger vision models at both structural scales, but metric geometry is only weakly converged. It does not prove the conjecture or establish that training causes the convergence.
- The source's analysis is limited to zero-dimensional persistent-homology spanning structure, a fixed-relation formulation of metric agreement and a single Riemannian metric approximation ([[you2026converges]], Section 5).
- The paper challenges a local-neighbourhood-only reading of convergence; its result is compatible with the local alignment reported by [[groger2026revisiting]] and extends the convergence to global relational structure.
- The training objectives, targets, initialization, algorithms and scale regimes of the model suite are not reported in a form that fixes conditions here, so those parts are listed as unreported.
