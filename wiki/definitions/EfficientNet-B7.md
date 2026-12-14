---
type: definition
kind: object
family: trained-model
summary: "Google's largest EfficientNet of 2019, scaled in depth, width and resolution together, on Hugging Face as google/efficientnet-b7."
aliases: [EfficientNet-b7, EfficientNet B7]
axis: architecture
source: "[[tan2019efficientnet]]"
locator: "Table 2; Section 5.2"
# Release
developer: Google
released: "2019-05"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/google/efficientnet-b7/raw/main/config.json
# Size
parameters: 66e6
layers: 55
width: 2560
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Batch normalization]]"
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer: "[[RMSProp]]"
schedule:
batch-size:
precision:
multi-token-prediction:
data: "ImageNet-1k"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**EfficientNet-B7** is the largest of the EfficientNets, the family of image-classification convolutional networks that [[tan2019efficientnet]] scales from a searched baseline by growing depth, width and resolution together by fixed ratios, and the size at which the paper reports 84.3% top-1 accuracy on ImageNet with 66M parameters and 37B FLOPS. It is a pure convolutional network built from mobile inverted bottleneck blocks (MBConv) with squeeze-and-excitation, scaled up from the baseline EfficientNet-B0 by the compound coefficient (the paper's `φ`), and it reads an image of 600 by 600 pixels and classifies it into one of the 1,000 classes of ImageNet. This entry is the `google/efficientnet-b7` checkpoint on Hugging Face: its published configuration gives the final feature width as 2560 and the activation as swish, which is the SiLU of the paper.

```quote
In particular, our EfficientNet-B7 achieves state-of-the-art 84.3% top-1 accuracy on ImageNet, while being 8.4x smaller and 6.1x faster on inference than the best existing ConvNet. [...] In particular, our EfficientNet-B7 achieves 84.3% top1 accuracy with 66M parameters and 37B FLOPS, being more accurate but 8.4x smaller than the previous best GPipe (Huang et al., 2018).
```

## Remarks

- The architecture is the paper's: the baseline EfficientNet-B0 is a stem convolution, seven MBConv stages and a convolution–pool–classifier head (Table 1), and B7 scales the baseline by the compound coefficient, so depth, width and resolution all grow together (Section 4). The main building block is the mobile inverted bottleneck MBConv with squeeze-and-excitation (Section 4), and the activation is the SiLU of the paper (Section 5.2); the released configuration gives the same structure block by block — the stage counts `num_block_repeats = [1, 2, 2, 3, 3, 4, 1]`, the stage output channels `out_channels = [16, 24, 40, 80, 112, 192, 320]`, the kernel sizes, strides and expansion ratios of every stage, the activation `hidden_act = "swish"` — and its 55 MBConv blocks are the `layers` value (the sum of the configuration's `num_block_repeats`, which the paper does not print for B7), with the stem convolution and the top convolution of the head outside the count, the convention Table 1 of the paper uses for the baseline B0.
- The numbers come from the two sources the repository points to, and they describe the same model. The paper's Table 2 gives B7 as 84.3% top-1 accuracy, 97.0% top-5, 66M parameters and 37B FLOPS (Table 2, Section 5.2), and the checkpoint's own weights hold 66,347,960 parameters, excluding the running statistics of batch normalization, the count the paper gives as 66M. The paper does not print the per-model coefficients nor the input size of B7: it fixes the constants `α=1.2`, `β=1.1`, `γ=1.15` on the baseline (Section 4) and scales B1 to B7 with the compound coefficient `φ` of Equation 3 (Section 3.3). The published configuration records `depth_coefficient = 3.1`, `width_coefficient = 2.0` and `image_size = 600` as its own values, and they are not the paper's formula evaluated at one `φ`: with `φ = 3.1` the formula gives `w = 1.1^3.1 ≈ 1.34`, not 2.0, and `r = 1.15^3.1 ≈ 1.54`, an image of about 345 pixels, not 600. The final feature width 2560 of the `width` property is the configuration's `hidden_dim = 2560`, which the checkpoint's weights confirm at the top convolution of the head.
- The model is trained on ImageNet (the paper, Section 5.2; the model card names the dataset `imagenet-1k`) with the recipe of Section 5.2: [[RMSProp]] with decay 0.9 and momentum 0.9, batch norm momentum 0.99, weight decay 1e-5, an initial learning rate of 0.256 that decays by 0.97 every 2.4 epochs, SiLU activation, AutoAugment, stochastic depth with survival probability 0.8, and dropout that grows linearly from 0.2 for B0 to 0.5 for B7 — the 0.5 the released configuration gives. The paper does not state the batch size, the number of epochs or the training precision; those properties are left out.
- The weights are released: the Hugging Face model card gives the licence apache-2.0 and names the model as introduced in arXiv 1905.11946 and first released in the keras-team/keras repository. The paper states the release of the source code but no date; the month of this entry is the first version of the paper on arXiv (2019-05-28), and the card was written by the Hugging Face team, not by the releasing team.
- The paper describes the model as a stem convolution, MBConv stages with squeeze-and-excitation and a convolution–pool–classifier head (Table 1), and names no attention mechanism, positional encoding or query-key normalization; those properties are left out. The residual connection of each MBConv block and the norm placement around it are not properties the source states, and are left out. The source does not report any post-training beyond fine-tuning; `post-training` is left out.