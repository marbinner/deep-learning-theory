---
type: paper
title: "Mind the Gap: Understanding the Modality Gap in Multi-modal Contrastive Representation Learning"
authors: [Weixin Liang, Yuhui Zhang, Yongchan Kwon, Serena Yeung, James Zou]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2203.02053"
summary: "Reports that the embeddings of two modalities of multimodal contrastive models lie in separate regions of the shared space, traces the gap to initialization and the contrastive objective, and varies it."
review: draft
---

## What it shows

- The modality gap: in pretrained multimodal contrastive models covering texts, natural images, videos, medical images and amino-acid sequences, the embeddings of the two modalities lie in separate regions of the shared space ([[liang2022mind]], Section 1 and Figure 1(b)). The gap is already present when the encoders have random weights, and persists when the two encoders see the same data in the same modality (Section 1, Figure 1(c), and Section 2.3, Figure 2(c)).
- The cone effect: embeddings of trained and randomly initialized networks occupy a narrow cone, the average cosine similarity of two embeddings is positive, and nonlinearity and depth increase it (Section 2.1 and Section 2.2, Figure 2). Theorem 1 proves that one random ReLU layer increases the cosine similarity of two fixed vectors with high probability under a bound on their initial cosine similarity; Theorem 4 bounds below by $\beta$ the share of an intermediate output's variance due to the random initialization, with $\beta$ tied to the average cosine similarity of the previous layer.
- Contrastive learning preserves the gap: on 5,000 image-caption validation pairs of MSCOCO Caption, shifting CLIP's embeddings to close the gap increases its contrastive loss at temperature $\tau = 1/100$, where the observed gap distance is 0.82 and is a global minimum, while the repulsive structure disappears at higher temperatures (Section 4.2 and Figure 3). Fine-tuning CLIP on MSCOCO Caption at six temperatures decreases the gap monotonically with temperature (Section 4.2 and Supplementary Figure 8).
- The final gap has contributions from both initialization and optimization: training CLIP from scratch on MSCOCO Caption leaves a gap of $1.2991 \pm 0.0389$ from random initialization and $0.7457 \pm 0.0633$ when the text embeddings are orthogonally aligned to the image embeddings at initialization (Section 4.4).
- Varying the gap by shifting embeddings changes zero-shot classification accuracies on five datasets (Section 5.1, Table 1), and increasing the gap from $0.82$ to $0.97$ lowers denigration bias for all race groups on FairFace with a $0.0008$ drop in top-1 accuracy (Section 5.2, Table 2, and Appendix B.2).

> [!notation]
> - $\beta$ — the lower bound on the share of a layer output's variance due to random initialization, tied in the paper to the average cosine similarity of the preceding layer.
> - $\tau$ — the temperature of the contrastive loss.

## Limits

- The proved statement about a random ReLU layer concerns one feedforward layer of fixed vectors, not a deep trained encoder. The paper's Theorem 2 is stated informally, and the detailed version is Theorem 4 with an assumption on the trace of the conditional variance of the previous layer.
- The embedding-shift experiment and the fine-tuning experiment are on CLIP and MSCOCO Caption; the fairness experiment shifts embeddings of CLIP (ViT-B/32) by a direction computed on MSCOCO, while the zero-shot downstream experiment of Section 5.1 computes a modality gap vector for each task following Section 4.2 (Appendix B.1). The paper says its objective is to understand the gap, not to propose a method to close it.
- The simulation of mismatched data is six simulated image-text embedding pairs on a 3D unit sphere, with two mismatched pairs (Section 4.3 and Appendix A), and the paper says the effect of data misalignment on the loss landscape and the gap in practice remains for future work.
