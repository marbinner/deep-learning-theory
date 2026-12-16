---
type: result
summary: "In pretrained multimodal contrastive models covering texts, natural images, videos, medical images and amino-acid sequences, the embeddings of the two modalities lie in separate regions of the shared space."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 1 and Figure 1(b)"
assumes: ["[[Paired inputs from two modalities]]", "[[Two-encoder multimodal model]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Modality gap]]"]
review: draft
---

In pretrained [[Two-encoder multimodal model|two-encoder multimodal models]] trained with contrastive learning on [[Paired inputs from two modalities|paired inputs from two modalities]], the embeddings of the two modalities lie in separate regions of the shared embedding space: the source reports a clear [[Modality gap|modality gap]] for CLIP (images and text) and for models covering videos, medical images and amino-acid sequences. For CLIP the source gives the [[Symmetric contrastive loss over paired modalities|symmetric contrastive loss]] of Section 4.1; for the other models it only says that contrastive learning is a commonly used training strategy and does not state their loss.

```quote
In this work, we present the modality gap phenomenon:
As shown in Figure 1 (b),
CLIP’s image embeddings and text embeddings are located in two completely separate regions of the embedding space.
We find this phenomenon consistently across various multi-modal models, covering texts, natural images (39), videos (50), medical images (53), and amino-acid sequences (11).
```

## Method

Paired inputs are passed through the pretrained models, and their embeddings in the shared space are visualized in two dimensions by UMAP, with lines joining the two embeddings of a pair (Figure 1(b)). The models named in the source are CLIP, VideoCLIP, ConVIRT and CLASP, with embedding dimensions 512, 768, 512 and 768 (Figure 4 caption); the source says the gap is observed for models trained on different modalities.

## Remarks

- The report of the phenomenon in Figure 1(b) is a two-dimensional UMAP visualization; the source gives no numerical gap distance for these four pretrained models there.
- The source attributes the phenomenon not to the different data distributions or encoder architectures but to the cones of the two random initializations and to the contrastive objective (Section 1); the statements on this page separate those empirical findings.
- [[liang2022mind]] writes the modalities as texts, natural images, videos, medical images and amino-acid sequences; the source's examples of a model of a modality are CLIP for images and text, VideoCLIP for videos, ConVIRT for medical images and CLASP for amino-acid sequences.
- Section 4.1 illustrates contrastive learning with CLIP and gives its symmetric loss; the objective of the other pretrained models is not reported in the paper.
