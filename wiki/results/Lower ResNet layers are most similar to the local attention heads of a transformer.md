---
type: result
summary: The lower layers of a ResNet are most similar to the features of the most local attention heads of a vision transformer, and the similarity falls as more global heads are included.
rigor: empirical
provenance: published
source: "[[raghu2021vision]]"
locator: "Section 5, Figure 5"
assumes: ["[[JFT-300M]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
quantity: ["[[Centered kernel alignment (definition)]]"]
review: draft
---

The first encoder block of a vision transformer contains attention heads that attend over different distances. Taking subsets of those heads, from the most local to the most global, and computing the [[Centered kernel alignment (definition)|centered kernel alignment]] between the representation they produce and the lower layers of a ResNet on images of the ImageNet 2012 validation set, the similarity is highest for the most local heads and decreases monotonically as more global heads are included. The global heads therefore learn quantitatively different features from those of a ResNet's lower layers, which have a fixed and local receptive field.

```quote
The results, shown in Figure 5, which plot the mean distance for each subset against CKA similarity, clearly show a monotonic decrease in similarity as mean attention distance grows, demonstrating that access to more global information also leads to quantitatively different features than computed by the local receptive fields in the lower layers of the ResNet.
```

## Method

The subsets are taken from the attention heads of the first encoder block, ordered by the mean distance each head attends over, which is computed by weighting the pixel distances by the attention weights and averaging over 5,000 datapoints. The CKA is computed between the representation of each subset and the lower layers of the ResNet, on images of the ImageNet 2012 validation set, with the models pretrained on JFT-300M. The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer of the pretraining, so those parts of the setup are not conditions here.

## Remarks

- The same paper reports that the lower transformer layers attend both locally and globally while the higher layers attend entirely globally, and that with ImageNet alone rather than JFT-300M pretraining the lower layers of ViT-L/16 and ViT-H/14 do not learn to attend locally, while those of ViT-B/32 do ([[raghu2021vision]], Section 5 and Appendix C).
- The comparison is between a subset of the heads of one block and a whole layer of the ResNet, and the source does not repeat it for other blocks.
