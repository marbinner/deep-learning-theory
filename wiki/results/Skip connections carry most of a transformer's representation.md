---
type: result
summary: In a vision transformer, the skip connection carries most of the hidden representation throughout the network, more than in a ResNet, and its share moves from the class token to the spatial tokens midway.
rigor: empirical
provenance: published
source: "[[raghu2021vision]]"
locator: "Section 6, Figure 7"
assumes: ["[[ImageNet]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
review: draft
---

In a vision transformer, each block adds its output to its input through a skip connection, and the norm ratio of the skip branch to the long branch measures how much of the representation the skip connection carries. For ViT-B/16 that ratio is much higher throughout the network than for a ResNet, and it has a phase transition: in the first half of the network the class token is propagated mainly by the skip connection while the spatial tokens have a large contribution from the long branch, and in the second half this is reversed. The source reads this as the skip connection propagating the representation faithfully from lower to higher layers, which is what makes the similarity of two such layers large.

```quote
To study their effect, we plot the norm ratio $||z_{i}||/||f(z_{i})||$ where $z_{i}$ is the hidden representation of the $i$th layer coming from the skip connection, and $f(z_{i})$ is the transformation of $z_{i}$ from the long branch (i.e. MLP or self-attention.) [...] We observe a striking phase transition: in the first half of the network, the CLS token (token 0) representation is primarily propagated by the skip connection branch (high norm ratio), while the spatial token representations have a large contribution coming from the long branch (lower norm ratio). Strikingly, in the second half of the network, this is reversed.
```

## Method

The comparison is between the ViT-B/16 trained on ImageNet and a ResNet50, on the representations of the layers of both models. The source also reports a cosine-similarity analysis of the same skip and long branches in its Figure E.2. It supports the reading with an intervention: it trains several transformers with the skip connection of one block removed, for varying blocks, and reports that the layer similarities are partitioned on either side of the block that loses it, at a cost of about 4% accuracy when the block is in the middle of the network.

The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer of the pretraining, so those parts of the setup are not conditions here.

## Remarks

- The source's own reading is that the uniform similarity structure of a transformer is due to its skip connections, which propagate representations faithfully from lower to higher layers ([[raghu2021vision]], Section 6).
- The norm ratio compares the two branches of one block and is not by itself a similarity between layers; the paper's claim about the similarity structure rests on the intervention of Figure 8 as well.
