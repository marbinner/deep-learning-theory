---
type: result
summary: "On MSCOCO Caption image-caption pairs, each random initialization of a two-encoder model forms a distinct cone, and the embeddings of the two modalities are separated at initialization."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 1, Figure 1(c), and Section 2.3, Figure 2(c)"
assumes: ["[[MSCOCO]]", "[[Two-encoder multimodal model]]", "[[Randomly initialized weights]]"]
unreported: [objective, algorithm]
shows: ["[[Modality gap]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

On 5,000 image-caption validation pairs of [[MSCOCO]], 25 draws of the weights of a [[Two-encoder multimodal model|two-encoder multimodal model]] with [[Randomly initialized weights]] each form a distinctively different cone in the shared embedding space, and the embeddings of the two modalities are separated at initialization. The source reports the same behaviour for ResNet, Vision Transformer and Text Transformer encoders, on ImageNet-pretrained models and with random noise inputs, and reports that the gap remains when the two encoders operate on the same data in the same modality.

```quote
In Figure 2 (c), we randomly initialized a model 25 times, and plotted its extracted embeddings on the same real data (i.e., MSCOCO Caption) via UMAP visualization (41).
We found that each random initialization forms a distinctively different cone. This phenomenon holds across various neural network architectures and input modalities (ResNet, Vision Transformer or Text Transformer),
on ImageNet-pretrained models (Supp. Figure 13),
on PCA visualization (Supp. Figure 7), or with random noise inputs (Supp. Figure 5).
Since a multi-modal model consists of two encoders, which creates different cones at random initialization, this explains how the modality gap is present at initialization. [...] Figure 2 (c) shows the gap still exists even if the two encoders operate on the exact same data in the exact same modality.
```

## Method

The source initializes a model 25 times and plots the embeddings of 5,000 image-caption pairs from the validation set of MSCOCO Caption for each initialization in two dimensions by UMAP (Figure 2(c), repeated with PCA in Supplementary Figure 7), and also visualizes embeddings for random noise inputs (Supplementary Figure 5; the paper does not name the projection there). The same test is run with a ResNet, a Vision Transformer and a Text Transformer, and with Gaussian noise images and random integer text sequences (Section 2.1 and 2.3). The embeddings of a randomly initialized ResNet have an average pairwise cosine similarity of almost $0.99$ (Section 2.1).

## Remarks

- The finding is an observation of the geometry of randomly initialized encoders: it shows that a gap is present without training, not that the gap of a trained model equals that of its initialization.
- The source reports the separation as a two-dimensional UMAP or PCA plot and gives the average cosine similarity of a randomly initialized ResNet but not a gap distance for each random initialization.
- The visualizations are of the final layer of each encoder; for the ResNet the embeddings are extracted before the final linear layer (Section 2.1, footnote 1).
