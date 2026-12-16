---
type: paper
title: "The Neglected Tails in Vision-Language Models"
authors:
  - "Shubham Parashar"
  - "Zhiqiu Lin"
  - "Tian Liu"
  - "Xiangjue Dong"
  - "Yanan Li"
  - "Deva Ramanan"
  - "James Caverlee"
  - "Shu Kong"
year: 2024
venue: "2024 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR), pages 12988–12997"
arxiv: "2401.12425"
doi: "10.1109/CVPR52733.2024.01234"
summary: "Counts concept synonyms in LAION texts with an LLM, shows the concept distribution is long-tailed and that per-class zero-shot accuracy of OpenCLIP correlates with concept frequency, and mitigates the gap with synonyms or retrieved data."
review: draft
---

## What it shows

- Concept frequency in LAION-400M and LAION-2B, estimated by enumerating a concept's synonyms with ChatGPT, string-matching them in the pretraining texts and filtering irrelevant matches with Llama-2, is long-tailed for the 1,000 ImageNet classes (Section 3.1, Figure 1a).
- Per-class zero-shot accuracy of OpenCLIP models trained on LAION correlates strongly with the log-scaled concept frequency: CLIP reaches 60–80% mean accuracy on ImageNet but below 10% on concepts like the night snake (Figure 1b); the same imbalance appears in CLIP and MetaCLIP, trained on private web-scraped data, and across eight more benchmarks, in the majority of them: the correlation deteriorates for DTD, whose class names are ambiguously labelled (Section 3.2, Table 7).
- Even "balanced" curation does not remove the tail: MetaCLIP caps each of its 500K search queries at 20K images but averages ~1.2K, and over half its queries return fewer than 50 samples (Section 3.2).
- Prompting with a concept's most frequent synonym in the pretraining texts (REAL-Prompt) beats the DCLIP and CuPL prompts on the benchmarks where they report numbers (Table 1), and combines with the hand-crafted OpenAI templates for a further gain (Table 1, Table 4), and training a linear classifier on 500 retrieved pretraining images per concept (REAL-Linear) rivals the retrieval-augmented REACT with 5% of its images and 1% of its compute (Tables 1 and 3).

## Limits

- Frequency is counted from pretraining texts only, by string matching over LLM-enumerated synonyms, and the captions the filter rejects are excluded from the count. The paper tunes each concept's definition for the filtering Llama-2 until it reaches >85% retrieval precision on a validation set of 32 image-text pairs per concept (Section 3.2).
- The correlation between frequency and accuracy is a cross-concept association over 1,000 classes of one benchmark; the paper does not vary a concept's frequency and measure the effect, as [[udandarao2024zero]] does with controlled corpora.
- The mitigation results are on zero-shot recognition benchmarks; whether they transfer to other tasks or to generative use is not measured.