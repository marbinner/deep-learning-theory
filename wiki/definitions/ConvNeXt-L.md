---
type: definition
kind: object
family: trained-model
summary: "Meta's large ConvNeXt of 2022, a convolutional network redesigned after the vision transformer, on Hugging Face as facebook/convnext-large-224."
axis: architecture
source: "[[liu2022convnet]]"
locator: "Section 3, Table 1, Table 5 and Appendix A"
# Release
developer: "Meta AI (Facebook AI Research), with UC Berkeley"
released: "2022-01"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/facebook/convnext-large-224/raw/main/config.json
# Size
parameters: 198e6
active-parameters:
layers: 36
width: 192
ffn-width: 768
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule:
batch-size: "4096 images"
precision:
multi-token-prediction:
data: "ImageNet-1K, the 1.2 million training images of [[ImageNet]]; the ImageNet-22K pre-trained variants are pre-trained on ImageNet-22K, the full dataset of 21,841 classes with about 14 million images ([[ImageNet-21k]]), and fine-tuned on ImageNet-1K"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ConvNeXt-L** is the large variant of ConvNeXt, the family of pure convolutional networks that [[liu2022convnet]] builds by "modernizing" a standard ResNet toward the design of the vision transformer, step by step, until every module is a standard ConvNet module. Its four stages have channel counts (192, 384, 768, 1536) and block counts (3, 3, 27, 3), 36 blocks in all, with the channel count doubling at each new stage; each block holds one 7×7 depthwise convolution, one [[Layer normalization (definition)|layer normalization]] and a pointwise feed-forward block of [[GELU]] activation and four times the width of the stage, and the blocks are joined by [[Residual connection|residual connections]] with a learned per-channel scale of initial value 1e-6. The stem is a patchify convolution of 4×4 and stride 4, each stage change is a separate 2×2 stride-2 convolution preceded by a layer normalization, and a global average pooling and a linear head read the last stage. This entry takes the checkpoint `facebook/convnext-large-224` trained on ImageNet-1K: its published configuration gives the depths, the channel counts, the activation and the patch size that the paper states, and the paper reports 198M parameters, 84.3% top-1 accuracy at 224² trained on ImageNet-1K, and 85.5% at 384²; pre-trained on ImageNet-22K and fine-tuned on ImageNet-1K, the same architecture reaches 86.6% and 87.5% at those resolutions. Training runs 300 epochs with [[AdamW]] at base learning rate 4e-3, weight decay 0.05 and batch size 4096, with a 20-epoch linear warmup followed by cosine decay, stochastic depth 0.5 and an exponential moving average of the weights at rate 0.9999.

```quote
We construct different ConvNeXt variants, ConvNeXt-T/S/B/L, to be of similar complexities to Swin-T/S/B/L [45]. [...] The variants only differ in the number of channels $C$, and the number of blocks $B$ in each stage. [...] We train ConvNeXts for 300 epochs using AdamW [46] with a learning rate of 4e-3. There is a 20-epoch linear warmup and a cosine decaying schedule afterward. We use a batch size of 4096 and a weight decay of 0.05. [...] Layer Scale [74] of initial value 1e-6 is applied. We use Exponential Moving Average (EMA) [51] as we find it alleviates larger models' overfitting.
```

## Remarks

- The released weights of `facebook/convnext-large-224` are the ImageNet-1K-trained model of Table 1 of the paper; the repository also holds ImageNet-22K pre-trained and fine-tuned variants, `convnext-large-224-22k` and `convnext-large-224-22k-1k`. The entry's `data` names both routes the paper reports for this architecture.
- The paper reports the parameter count as 198M and the accuracies as 84.3% at 224² and 85.5% at 384² trained on ImageNet-1K, and 86.6% and 87.5% after ImageNet-22K pre-training (Table 1, Section 3.2); the published configuration gives the architecture behind them: `depths = [3, 3, 27, 3]`, `hidden_sizes = [192, 384, 768, 1536]`, `hidden_act = gelu`, `patch_size = 4`, `num_channels = 3`, `image_size = 224`, `layer_scale_init_value = 1e-6`, and 1000 output classes. Where the two agree the entry takes the paper's numbers; the configuration adds nothing the paper does not state, except the number of output classes.
- The `width` and `ffn-width` properties name one number each, and ConvNeXt-L has four stage widths (192, 384, 768, 1536) and four feed-forward widths; the entry records the first stage's numbers, 192 and 768. The feed-forward width is four times the width of its stage, the inverted bottleneck of expansion ratio 4 that the paper adopts in Section 2.4; the paper's Table 9 states this ratio for ConvNeXt-T, and the released implementation applies it at every stage.
- The `token-mixer` property is left empty: the token mixing of the blocks is a 7×7 depthwise convolution (Section 2.5), and the wiki has no entry of the token-mixer family for a depthwise convolution. The `schedule` property is left empty for the same reason: the schedule is a 20-epoch linear warmup followed by cosine decay (Section 3.1, Table 5), and the wiki's entries [[Linear warmup]] and [[Cosine decay]] are the two rules separately, not their combination.
- The block structure — depthwise convolution, then layer normalization, then the two pointwise convolutions with one GELU between them, then the learned scale and the residual addition — is stated by the paper for ConvNeXt-T in Table 9 and Figure 4, and the paper says the variants differ only in `C` and `B` (Section 3); the entry reads the block of ConvNeXt-L from that statement and from the released implementation. The official repository licenses the code under MIT, while the model card of the Hugging Face checkpoint states the license of the weights as Apache 2.0; the entry takes the license of the weights from the card.
- The entry's release date is that of the first version of the paper, 10 January 2022, which announces the family and its models; the weights first appear in the official repository in the week of that announcement and on Hugging Face on 2 March 2022, when the paper was last revised. The `precision` is left empty: the configuration's `torch_dtype` of float32 is the format in which the weights are stored, and neither the paper nor the card states the precision of training. The paper does not state how many tokens the model was trained on, whether queries and keys are normalized, or where the normalization stands relative to the block in the sense of the `norm-placement` property; those properties are left out.
- The accuracies of Table 1 are the paper's own measurements at the resolutions and the batch sizes it lists; the entry does not re-measure them. The isotropic ConvNeXt-L of Section 3.3, with 36 blocks of width 1024 and no downsampling, is a different model and is not what this entry describes.