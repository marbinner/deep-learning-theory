---
type: result
summary: Across crossmatched astronomical imaging and spectral modalities, calibrated local MKNN alignment tracks physics-probe performance while global CKA does not, apart from a borderline CKA correlation for DESI spectra versus HSC ($p=0.03$).
rigor: empirical
provenance: published
source: "[[universetbd2025platonic]]"
locator: "Abstract; Sections 3.1 and 3.2, Figures 1 to 6"
assumes: ["[[Crossmatched JWST, HSC, Legacy Survey and DESI galaxy observations]]"]
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [objective, target, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

On crossmatched observations of the same galaxies across JWST, HSC and Legacy Survey imaging and DESI spectra, physics performance scales with model capacity and calibrated local neighbourhood alignment tracks that performance across modalities, while global CKA does not, apart from a borderline CKA correlation for DESI spectra versus HSC ($p=0.03$). Linear-probe coefficient of determination for redshift, stellar mass and specific star-formation rate correlates with parameter count (Spearman rank correlation $0.508$ on JWST, p-value $0.004$; $0.589$ on HSC, p-value $0.0005$), and the local MKNN alignment increases with probe score within families, across modalities (including DESI spectra versus HSC imagery, which share essentially no low-level statistics) and across architectures. Removing the physics probe subspace reduces both MKNN and CKA while removing a random subspace does not. The source reads this as support for the Aristotelian local-neighbourhood reading of the [[Platonic representation hypothesis]] over the strict global reading.

```quote
We find that physics performance scales predictably with capacity; probe directions align consistently with expected astrophysical correlations and selection effects; and local (but not global) embedding alignment tracks physics performance, including between DESI spectra and HSC imagery—modalities that share essentially no low-level statistics. Our results support the ARH over the strict PRH, demonstrate astronomy’s value as an experimental framework for neural representation learning, and suggest that astro-foundation models can build on general-purpose pre-trained architectures, capitalizing on the broader open machine learning community’s already-spent computational investment.
```

## Method

The source evaluates eleven foundation-model families spanning ViT, ConvNeXtv2, DINOv3, IJEPA, VJEPA, ViT-MAE, LLaVA-1.5, PaliGemma, CLIP, AstroPTv2 and Specformer, frozen and without astronomy-specific fine-tuning, on crossmatched HSC, Legacy Survey and JWST imaging and DESI spectra. Linear probes trained with 10-fold cross-validation on 45,000 COSMOS-Web galaxies predict redshift, stellar mass and specific star-formation rate from frozen embeddings. Alignment is measured by permutation-calibrated mutual $k$-nearest neighbours (MKNN, $k=10$) and CKA following [[groger2026revisiting]]. Tests include within-family adjacent size pairs, cross-modal pairs (JWST-HSC, Legacy-HSC and DESI-HSC), cross-architectural pairs on the 1.67k JWST-HSC sample, and an intervention removing the joint probe-defined physics subspace in 21 ViT–ConvNeXtv2 pairs.

## Remarks

- This measurement supports a local-neighbourhood reading of cross-modal convergence across very different modalities, but it does not refute the [[The platonic representation hypothesis (conjecture)]]: global CKA is one measure, the study is correlational, and the authors themselves describe the Aristotelian hypothesis as a refinement. No `supports` or `contradicts` relation is recorded.
- The authors report that DINOv3 student models align increasingly with their teacher while aligning less with the rest of the basket, PaliGemma trends negatively with scale as capacity is added to a fixed vision tower, and AstroPTv2 does not dominate general-purpose models ([[universetbd2025platonic]], Sections 3.2 and 4).
- The study's limitations include uneven cross-modal sample sizes, only three physical properties, a cross-architectural test restricted to the 1.67k JWST-HSC sample, and DINOv3 checkpoints that confound distillation with other training differences ([[universetbd2025platonic]], Section 4).
- The training targets, initialization, algorithms and scale regimes of the model suite are not reported in a form that fixes conditions here, so those parts are listed as unreported.
