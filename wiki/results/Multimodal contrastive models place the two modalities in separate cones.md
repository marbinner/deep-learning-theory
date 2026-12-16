---
type: result
summary: "On 5,000 MSCOCO Caption validation pairs, image and text embeddings of pretrained encoders lie in two separate regions of the shared space, and the separation also appears with random weights."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 1, Figure 1; Sections 2.1 and 2.3, Figure 2"
assumes: ["[[MSCOCO]]"]
shows: ["[[Modality gap]]"]
unreported: [objective, algorithm, regime]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

In multimodal contrastive models the image embeddings and the text embeddings occupy two separate regions of the shared embedding space, a phenomenon called the **modality gap**. On 5,000 image-caption pairs from the validation set of [[MSCOCO|MSCOCO Caption]], embeddings of three pretrained encoders — ResNet-18 pretrained on ImageNet, and the vision transformer and text transformer of a CLIP model pretrained on MSCOCO Caption — have average pairwise cosine similarities $0.56$, $0.47$ and $0.51$, with minimum pairwise similarities $0.23$, $0.05$ and $0.01$, all positive. A randomly initialized ResNet has average pairwise cosine similarity $0.99$. Each encoder therefore confines its embeddings to a narrow cone, and different random initializations produce different cones (Figure 2 and Section 2.3).

```quote
In this work, we present the modality gap phenomenon:
As shown in Figure 1 (b),
CLIP’s image embeddings and text embeddings are located in two completely separate regions of the embedding space.
We find this phenomenon consistently across various multi-modal models, covering texts, natural images (39), videos (50), medical images (53), and amino-acid sequences (11).
Interestingly, this phenomenon still holds even when we embed using multi-modal models with random weights (Figure 1 (c)).
```

## Method

The source embeds image-caption pairs with pretrained multimodal contrastive models and with models whose weights are random, and visualizes the embeddings in two dimensions with UMAP (Figure 1). For the cone effect, it extracts 5,000 embeddings from ResNet-18 before its final linear layer (pretrained on ImageNet), and from a vision transformer and a text transformer (pretrained CLIP on MSCOCO Caption), computes the cosine similarity of all pairs of the 5,000 embeddings, and repeats the measurement for randomly initialized models and random-noise inputs (Section 2.1 and Figure 2; Supplementary Figure 5).

## Remarks

- The source finds the cone effect stronger in randomly initialized encoders than in trained ones, and also with random-noise inputs, so it argues that unbalanced data distributions are not necessary for the cone effect (Section 2.1).
- Different random initializations form visibly different cones in UMAP plots of 25 random initializations on the same 5,000 MSCOCO Caption pairs, and the gap also appears when two encoders operate on the same data and modality (Section 2.3, Figure 2(c)).
- The two-modality separation is a measured geometric property; the source's explanation splits the cause between the cone effect at initialization and the contrastive objective during training (Sections 2 to 4).
