---
type: paper
title: "Scaling Open-Vocabulary Object Detection"
authors: [Matthias Minderer, Alexey Gritsenko, Neil Houlsby]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023), Main Conference Track"
arxiv: "2306.09683"
doi: 10.52202/075280-3191
aliases: ["OWLv2 paper"]
summary: "Introduces OWLv2, an efficient variant of the OWL-ViT open-vocabulary detector, and OWL-ST, a self-training recipe that scales detection training on Web image-text pairs to billions of examples."
review: draft
---

## What it shows

- OWLv2 is an optimized variant of the OWL-ViT detection architecture that reduces training FLOPs by approximately 50% and doubles training throughput, with three ingredients: token dropping (dropping the lower half of image patches by mean pixel variance during training), an objectness head with instance selection (boxes, class scores and losses computed only for the top $k$ tokens by objectness during training), and mosaics (for self-training, raw images combined into grids of up to $6\times 6$ in equal proportions, averaging 13.2 raw component images per training example; fine-tuning uses mosaics up to $3\times 3$), plus a variant of the Adafactor optimizer and an open-ended inverse square-root schedule with a time-scale of 10,000 steps (Sections 3.2, A.6); at inference the model is identical to the original OWL-ViT.
- The OWL-ST recipe self-trains a detector on pseudo-boxes that an existing open-vocabulary detector predicts on WebLI image-text pairs, queried with all word N-grams (up to length 10) of the image-associated text, filtered by a detection-confidence threshold, and then optionally fine-tunes briefly on human-annotated detection data (Section 3).
- OWLv2 surpasses previous state-of-the-art open-vocabulary detectors at comparable training scales ($\approx$10M examples); with OWL-ST scaled to over 1B examples and an L/14 architecture, AP on LVIS rare classes, for which the model has seen no human box annotations, improves from 31.2% to 44.6% (43% relative improvement); the largest model, ViT-G/14, reaches 47.2% mAP$_{\text{rare}}$ (Abstract, Sections 4.2, 4.5, Table 1).
- Fine-tuning on a target dataset improves performance on the fine-tuned classes but reduces open-world (out-of-distribution) performance in proportion to the fine-tuning duration, and this trade-off improves through weight-space ensembling (averaging) of the self-trained and the fine-tuned checkpoints, which improves the Pareto-frontier for all ensemble mixing ratios (Section 4.6, Figure 5).
- Human-curated pseudo-label label spaces help on the classes they include but generalize poorly to unseen classes and datasets, while machine-generated N-gram queries from image-associated text the paper's results suggest drive open-vocabulary generalization (Section 4.3, Figure 2).

## Limits

- The paper's results are detection experiments on WebLI pseudo-annotations and the LVIS and ODinW benchmarks; no theory is proved about the method.
- The pseudo-annotation label space affects evaluation: models trained on a human-curated label space that includes the evaluation dataset's classes (e.g. LVIS) may not be considered fully open-vocabulary for those classes (Section 3.1).
- The amount of compute and data needed for self-training is the main limitation, and its cost likely increases faster than resources can realistically be grown (Section 5).
