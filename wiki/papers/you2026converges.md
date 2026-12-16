---
type: paper
title: "What Converges in the Platonic Representation Hypothesis? Structure over Geometry"
authors: ["Junwon You", "Mihyun Jang", "Sangwoo Mo", "Jae-Hun Jung"]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.27252"
summary: "Separates relational structure from metric geometry at local and global scales, finding cross-modal relational structure converges with capacity at both scales while stricter distance agreement weakens the trend."
review: draft
---

## What it shows

- Argues that prior local-versus-global comparisons of the [[Platonic representation hypothesis]] confound structural scale (local versus global) with what is compared: relational structure (which samples are related) versus metric geometry (quantitative distances, similarities or correlations) (Section 1).
- Builds a controlled $2\times 2$ framework: local relational structure is mutual $k$-nearest neighbours (mKNN), global relational structure is a new $H_0$ skeleton overlap, the fraction of shared minimum-spanning-tree edges, which coincides with the $H_0$ death-edge set of the Vietoris-Rips filtration under deterministic tie-breaking (Section 3.2, Proposition 1); distance-aware variants weight shared relations by an exponential of the log-distance mismatch with a stringency tolerance parameter (Section 3.3).
- On 204 vision-language pairs from the [[huh2024platonic]] protocol (1,024 paired samples from [[WIT image-caption pairs|WIT]], 12 language models from BLOOMZ, OpenLLaMA and LLaMA, 17 vision transformers from ImageNet-21K, MAE, DINOv2 and CLIP), aggregation-aware permutation calibration leaves all 204 pairs significant for both mKNN and $H_0$ skeleton overlap; within language-model families calibrated alignment generally increases with capacity, larger vision models tend to exhibit stronger alignment, and this capacity-dependent pattern holds for both local and global relational structure; the two scores correlate at Spearman rank correlation 0.968 across the 204 pairs (Section 4.2).
- Distance-aware measures weaken at similar rates at both scales as distance agreement becomes stricter, and the capacity-dependent signature flattens: at the strictest tolerance, $89.7\%$ of local alignments remain significant versus $40.2\%$ of global alignments (Section 4.3). The same weakening is found with a locally estimated Riemannian metric approximation (Section 4.4) and in 143 video-text pairs, where $86.0\%$ of local alignments remain significant at the strictest tolerance versus $46.9\%$ of global alignments (Section 4.5).
- Concludes that relational structure converges beyond local neighbourhoods to global spanning structure, while metric geometry shows substantially weaker convergence; the question is what aspects of structure are shared rather than simply local versus global (Section 5).

## Limits

- The analysis is limited to $H_0$ spanning structure as one form of global relational structure, a fixed-relation formulation of metric agreement, and a single Riemannian metric approximation (Section 5).
- The experiments use a 1,024-pair subset of WIT and the model families of the [[huh2024platonic]] protocol for vision-language, and 1,024 video samples from PVD with VideoMAE, DINOv2, CLIP and the same 12 language models together with Gemma-2-9B-IT, spanning the BLOOMZ, OpenLLaMA, LLaMA and Gemma families, for video-text (Appendix A); other modalities and architectures are not tested.
- The paper is a measurement study: it does not show that training causes the observed alignment or derive convergence from capacity, and it computes alignment as the maximum over all layer pairs with permutation calibration (Sections 3.4 and 4.1).
