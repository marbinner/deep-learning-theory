---
type: paper
title: "No \"Zero-Shot\" Without Exponential Data: Pretraining Concept Frequency Determines Multimodal Model Performance"
authors:
  - "Vishaal Udandarao"
  - "Ameya Prabhu"
  - "Adhiraj Ghosh"
  - "Yash Sharma"
  - "Philip H. S. Torr"
  - "Adel Bibi"
  - "Samuel Albanie"
  - "Matthias Bethge"
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024), pages 61735–61792"
arxiv: "2404.04125"
doi: "10.52202/079017-1973"
summary: "Measures 34 multimodal models on five web-crawled pretraining datasets and reports that the performance on a concept grows log-linearly with its frequency in the pretraining data, a trend that survives controls and synthetic data."
review: draft
---

## What it shows

- Across 34 multimodal models (10 CLIP and 24 text-to-image) and five web-crawled pretraining datasets (CC-3M, CC-12M, YFCC-15M, LAION-400M, LAION-Aesthetics), the performance on a concept grows log-linearly with the number of pretraining examples of that concept: across all 16 plots of model type, task, architecture, dataset and metric, a clear log-linear relation holds between concept frequency and zero-shot performance (Sections 3.1–3.2, Figures 2–3).
- The trend is not an artefact of samples similar to the test set: after pruning the 50 million pretraining samples most similar to ImageNet-val from LAION-200M, the log-linear relation persists despite a substantial drop in absolute performance (Section 4.1); and it persists on models pretrained on the purely synthetic SynthCI-30M corpus (Section 4.2).
- Concepts with no detected pretraining example perform worse on average than non-zero frequency concepts, especially the most frequent (Appendix J, Table 6); in the three LAION-400M rows the zero-frequency bin is above the 1-10 bin for ViT-B-32 (47.41 against 46.42) and ViT-L-14 (60.44 against 58.87), and slightly below it for ViT-B-16 (51.77 against 52.09); the main plots exclude them because frequency estimation is noisy, and including them leaves the trend intact (Figure 25).
- Pretraining concept distributions are extremely long-tailed — over two-thirds of concepts occur at almost negligible frequencies (Section 5, Finding 1) — and the least frequent concepts, gathered into the "Let It Wag!" benchmark of 290 concepts and 130K test images, are where models underperform most: the source reports that all 40 tested CLIP models score below their own ImageNet accuracy, "upto 20% lower absolute accuracies compared to ImageNet" (Section 6), and the drops computed from the accuracies Table 9 lists run from 11.53 to 36.80 percentage points, across model scales and the 10 pretraining distributions the source names (Section 6, Figure 6, Appendix O).
- The log-linear trend is an empirical fit, not a law: the relation dips at the very highest frequencies, which the authors attribute to ambiguous and broad concepts (Appendix L), and they state that no theoretical framework explains the trend (Appendix R).

A short version of this work was accepted at DPFM, ICLR 2024, as the arXiv comment of the record names; this note describes the full paper.

## Limits

- The log-linear fit describes the measured range; the source offers no mechanism for it (Appendix R, "Towards a Theoretical Model for the Log-Linear Scaling Trends").
- Concept frequency is estimated from captions by lemmatized unigram indexing and from images with a tagger (RAM++); the estimates are noisy enough that zero-frequency concepts are excluded from the main plots (Appendices I and J), and a concept neither index nor tagger matches looks absent.
- The study covers contrastively pre-trained vision–language models and text-to-image models evaluated zero-shot; it does not measure fine-tuned models or models trained on curated data.