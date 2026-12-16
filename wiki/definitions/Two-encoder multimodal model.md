---
type: definition
kind: object
axis: architecture
summary: "A model with two encoders, one for each of two data modalities, that map their inputs into a shared embedding space."
source: "[[liang2022mind]]"
locator: "Section 1 and Figure 1(a)"
review: draft
---

A **two-encoder multimodal model** has two encoders, one for each of two data modalities, that map inputs from the two modalities into a shared embedding space. In the setting of the source the embeddings are placed on a hypersphere and compared by cosine similarity, and the model is trained so that paired inputs have high similarity among the pairs of a batch.

```quote
Multi-modal models map inputs from different data modalities (e.g. image and text) into a shared representation space (Figure 1 (a)). [...] Since a multi-modal model consists of two encoders, which creates different cones at random initialization, this explains how the modality gap is present at initialization.
```

## Remarks

- The source studies models of this form whose two encoders are trained by a multimodal contrastive objective; the models shown in its Figure 1(b) are CLIP, VideoCLIP, ConVIRT and CLASP, with embedding dimensions 512, 768, 512 and 768 (Figure 4 caption).
- The definition fixes the two-encoder structure and the shared embedding space, not the particular encoders or their depths.
