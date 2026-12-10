---
type: result
summary: Vision transformers have a more uniform centered kernel alignment between their layers than ResNets, whose similarity is divided into stages.
rigor: empirical
provenance: published
source: "[[raghu2021vision]]"
locator: "Section 4, Figure 1"
assumes: ["[[JFT-300M]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
quantity: ["[[Centered kernel alignment (definition)]]"]
review: draft
---

Taking every pair of layers of a model and computing the [[Centered kernel alignment (definition)|centered kernel alignment]] between them gives a heatmap of the internal representation structure. For vision transformers pretrained on [[JFT-300M]] the heatmap is much more uniform than for ResNets: it has a grid-like structure, and the similarity between lower and higher layers is large. For the ResNets the similarity is divided into stages, with small values between lower and higher layers. The source reads the uniform structure as evidence that a transformer propagates representations from its lower to its higher layers more strongly than a ResNet does.

```quote
We observe clear differences between the internal representation structure between the two model architectures: (1) ViTs show a much more uniform similarity structure, with a clear grid like structure (2) lower and higher layers in ViT show much greater similarity than in the ResNet, where similarity is divided into different (lower/higher) stages.
```

## Method

The models are ViT-B/32, ViT-B/16, ViT-L/16 and ViT-H/14, and ResNet50x1 and ResNet152x2, all pretrained on JFT-300M unless otherwise specified; the representations are taken from the outputs of the blocks and from intermediate layers such as normalization layers and the hidden activations inside a transformer's MLP. The CKA is computed with minibatches of 1024 examples, 10240 examples in all, repeated 20 times and averaged, and the similarity of Figure 1 is computed on images of JFT-300M that the models did not see during training. The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer of the pretraining, so those parts of the setup are not conditions here.

## Remarks

- The paper's own limitation is that CKA summarizes a comparison of two layers into one number, and that more fine-grained methods may reveal variation that it hides ([[raghu2021vision]], Section 9).
- The authors attribute the uniformity to the skip connections, which carry most of the information of a transformer's representation and whose removal partitions the layer similarities on either side of the block that loses them (Section 6).
- The two model families also differ in depth and in width, so the heatmaps compare the architectures as they were trained and not in a controlled experiment that varies only the architecture.
