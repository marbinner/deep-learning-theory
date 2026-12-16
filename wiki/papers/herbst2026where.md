---
type: paper
title: "Where Does Alignment Emerge and What Does It Mean? A Closer Look at the Platonic Representation Hypothesis"
authors: ["Julia Herbst", "Simon Roschmann", "Quentin Bouniot", "Zeynep Akata"]
year: 2026
venue: "NeurIPS 2026 Workshop on Neural Network Artifacts as a New Data Modality (Spotlight)"
arxiv: "2611.12869"
summary: "Finds cross-modal alignment emerges in later layers and about 100 dimensions, persists with model capability on clean informative captions, and remains below within-modality alignment."
review: draft
---

## What it shows

- Evaluates unimodal vision models (DINOv2, DINOv3 and MAE ViT-L) against 21 generative language models from the BLOOMZ, Llama, Mistral, Qwen, Gemma and DeepSeek families plus two text embedding models, and compares them with explicitly aligned vision-language models and same-modality pairs, using mutual $k$-nearest-neighbour alignment ($k=10$, 1,024 pairs) and its calibrated variant on WIT, CC3M, COCO, DOCCI and shortened DOCCI captions (Section 2).
- Where alignment emerges: cross-modal alignment appears mainly in later layers and peaks at a mutual $k$-NN score of $0.143$ between DINOv3 layer 21 and Qwen3-8B layer 30 on WIT; final layers are not always the most aligned. PCA compression shows that retaining 40% of variance preserves or slightly improves alignment for most models, and the cross-modal alignment is largely captured within a subspace of about 100 dimensions, much smaller than the 1,536 to 5,120 original dimensions (Section 3.1). Within-modality alignment is much stronger, peaking at $0.538$ among vision models and about $0.5$ among language models (Section 3.1).
- Capability-alignment trend: on DOCCI, alignment with DINOv3 correlates with five-shot MMLU accuracy (Pearson correlation 0.66, p-value 0.001, also after calibration), with four-shot ARC Challenge accuracy (correlation 0.73, p-value 0.0002, also after calibration), but not significantly with GSM8K. The trend on short noisy WIT and CC3M captions is weaker (correlation 0.46, p-value 0.03 on WIT; correlation 0.26, p-value 0.25 on CC3M) and persists on DOCCI captions compressed to 10% of their length (correlation 0.59) (Section 3.2).
- Magnitude baselines: on COCO and DOCCI, unimodal vision-language alignment exceeds a mutual $k$-NN score of $0.3$, surpassing CLIP and SigLIP 2 but remaining below Qwen3-VL-Embedding-8B and far below the roughly $0.5$ score of same-modality models (Section 3.3).

## Limits

- The authors limit their empirical conclusions to the evaluated models, datasets and alignment metrics, and note that whether the findings generalize to modalities other than vision and language is open (Section 4, "Limitations").
- Mutual $k$-NN captures only one notion of representational alignment, and absolute scores depend on its hyperparameters, representation extraction choices and evaluation data (Section 4, "Limitations").
- The capability-alignment results are correlations across a suite of models, not controlled causal experiments; the source explicitly says alignment is not a universal proxy for language-model capability, as GSM8K shows no significant correlation (Section 3.2).
- The alignment analysis samples 1,024 pairs per dataset and uses the CLS token for vision models and mean pooling for language models (Section 2).
