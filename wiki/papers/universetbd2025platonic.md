---
type: paper
title: "The Platonic Universe: Do Foundation Models See the Same Sky?"
authors: ["UniverseTBD", "Trinidad Borrell", "Steven Dillmann", "Kshitij Duraphe", "Furkan Eris", "Kartheik Iyer", "Ashod Khederlarian", "Aman Kumar", "Giovanni Marraffini", "Michael J. Smith", "Shashwat Sourav", "Rocco Di Tella", "John F. Wu"]
year: 2025
venue: "arXiv preprint"
arxiv: "2509.19453"
summary: "Tests the Platonic and Aristotelian hypotheses in astronomy: local neighbourhood alignment, not global CKA, tracks physics performance across imaging and spectral modalities."
review: draft
---

## What it shows

- Uses astronomy as an experimental instrument, with crossmatched JWST, HSC and Legacy Survey imaging and DESI spectra as different projections of the same galaxies, and linear probes for redshift, stellar mass and specific star-formation rate as an external physical reference (Sections 1 and 2).
- Evaluates eleven foundation-model families from about $10^7$ to $10^{10}$ parameters, spanning supervised classification, self-distillation, joint-embedding prediction, masked autoencoding, vision-language pre-training and astronomy-specific architectures (ViT, ConvNeXtv2, DINOv3, IJEPA, VJEPA, ViT-MAE, LLaVA-1.5, PaliGemma, CLIP, AstroPTv2 and Specformer), frozen and without astronomy-specific fine-tuning; alignment is measured by permutation-calibrated mutual $k$-nearest neighbours (MKNN) and centered kernel alignment (CKA) (Section 2).
- Physics performance scales with capacity: linear-probe coefficient of determination against parameter count has Spearman rank correlation 0.508 (p-value 0.004) on JWST and 0.589 (p-value 0.0005) on HSC, and the relation persists controlling for architecture family; probe performance is correlated across JWST and HSC, and probe directions follow expected astrophysical correlations (Section 3.1).
- Local MKNN alignment tracks physics performance while global CKA does not: within-family MKNN correlations span 0.679 to 0.724 (p-value below 0.005) across the three imaging surveys, cross-modal MKNN against probe coefficient of determination is significant for JWST, Legacy and DESI spectra versus HSC imagery (the DESI case has essentially no shared low-level statistics), and cross-architectural MKNN correlates with probe coefficient of determination (rank correlation 0.455 on JWST, p-value 0.02; 0.432 on HSC, p-value 0.03); the CKA tests show no significant trend apart from a borderline CKA correlation for DESI spectra versus HSC (p-value 0.03), and removing the physics probe subspace reduces MKNN and CKA while removing a random subspace does not (Section 3.2).
- Reports anomalies that limit a pure scale story: DINOv3 student models align increasingly with their teacher as they grow while aligning less with the rest of the model basket, PaliGemma's cross-modal MKNN trends negatively with scale as capacity is added to a language trunk over a fixed vision tower, and the astronomy-specific AstroPTv2 does not outperform general-purpose models (Section 3.2 and Section 4).
- Concludes that the results support the Aristotelian Representation Hypothesis over the strict [[Platonic representation hypothesis]]: models agree on which galaxies are alike without agreeing on a global coordinate system (Section 4).

## Limits

- Cross-modal sample sizes are uneven: 1.67k galaxies for JWST-HSC, 102k for Legacy-HSC and 18.6k for DESI-HSC; only three physical properties are probed, and the cross-architectural test is restricted to the 1.67k JWST-HSC sample for tractability (Section 4, "Limitations").
- The DINOv3 checkpoints confound distillation with other training differences, which the authors say would require a controlled pre-training study to isolate (Section 4, "Limitations").
- Except for AstroPTv2 and Specformer, the models are not substantially pre-trained on astronomical data, and all models are evaluated frozen (Sections 2 and 4).
- The study reports correlations between alignment and physics performance, not a causal derivation, and it uses the permutation calibration of [[groger2026revisiting]], which assumes exchangeability of paired samples (Section 2).
