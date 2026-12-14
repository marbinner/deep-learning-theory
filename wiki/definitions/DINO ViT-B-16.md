---
type: definition
kind: object
family: trained-model
summary: "Meta's base vision transformer trained by self-distillation without labels, on Hugging Face as facebook/dino-vitb16."
axis: architecture
source: "[[caron2021emerging]]"
locator: "Section 3.1, Table 1"
# Release
developer: Meta AI
released: "2021-04"
open-weights: yes
license: "Apache 2.0"
modalities: image
config: https://huggingface.co/facebook/dino-vitb16/raw/main/config.json
# Size
parameters: 85e6
active-parameters:
layers: 12
width: 768
ffn-width: 3072
head-dimension: 64
attention-heads: 12
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "1024 images"
precision:
multi-token-prediction:
data: "ImageNet-1k, 1.2 million training images, without labels"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**DINO ViT-B-16** is Meta AI's base-size vision transformer, the ViT-B/16 backbone of DINO, the self-distillation method without labels of [[caron2021emerging]]: a student network trained to predict the output of a teacher network that is an exponential moving average of the student, on 1.2 million unlabeled ImageNet images. Its backbone is a vision transformer of 12 blocks of width 768 and 12 attention heads of width 64 ([[Multi-head attention|multi-head attention]] over 197 tokens: a 196-patch grid of 16×16 patches plus the `[CLS]` token), each block preceded by a [[Layer normalization (definition)|layer normalization]] and connected by a [[Residual connection|residual connection]], with [[GELU]] activations in a feed-forward block of width 3072 and [[Learned absolute position embeddings]] added to the patch embeddings. It was pretrained with [[AdamW]] at a batch size of 1024 images under a [[Cosine decay|cosine]] schedule with a 10-epoch linear warmup, with weight decay following its own cosine schedule from 0.04 to 0.4. The paper reports 85M parameters, 78.2% top-1 on ImageNet in linear evaluation and 76.1% with k-NN, and the released checkpoint on Hugging Face, `facebook/dino-vitb16`, is the pretrained backbone — without the projection head and without any fine-tuned head — under the Apache 2.0 licence.

```quote
The set of patch tokens and [CLS] token are fed to a standard Transformer network with a “pre-norm” layer normalization [11, 39].
The Transformer is a sequence of self-attention and feed-forward layers, paralleled with skip connections.
The self-attention layers update the token representations by looking at the other token representations with an attention mechanism [4].
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, at the address in `config`: `num_hidden_layers` 12, `hidden_size` 768, `intermediate_size` 3072, `num_attention_heads` 12, `hidden_act` "gelu", `image_size` 224, `patch_size` 16. The configuration has no entry for the key and value heads, the vocabulary or the sequence length, and these properties are left empty: the backbone is a plain vision transformer, with no key/value split, no tokenizer and no sequence it is made for.
- Table 1 of the paper gives the ViT-B/16 as 12 blocks, dimension 768, 12 heads and 197 tokens for 224² inputs, with 85M parameters "without counting the projection head"; `parameters` keeps the paper's 85M. The projection head of Section 3.1, a 3-layer MLP of hidden dimension 2048 followed by an $\ell_2$ normalization and a weight-normalized fully connected layer, is a training-time component that is discarded for the evaluations: the Hugging Face checkpoint carries the backbone only, while the `facebookresearch/dino` repository offers a full checkpoint with the backbone and projection-head weights of both the student and the teacher.
- The paper states the pre-training data as "the ImageNet dataset without labels" (Section 3.2) and evaluates on the ImageNet validation set; the 1.2 million training images are those of [[ImageNet]]. The ablation models of Section 5.1 and of the patch-size comparison (Figure 5) are trained for 300 epochs, while the paper states that the DINO models reported in Table 2 — including this ViT-B/16 — are trained for 800 epochs (Appendix, "Longer training"), with a batch size of 1024 distributed over 16 GPUs for ViT-S/16; the paper gives no training precision and `precision` is left empty.
- The training uses multi-crop augmentation, 2 global views at 224² and local views at 96² (Section 2), and the teacher is updated as an exponential moving average of the student with a cosine schedule from 0.996 to 1 (Section 3.1). The paper does not state these as properties of the backbone itself, and they are described here rather than entered as catalogue properties.
- `released` is the month the arXiv preprint first appeared, 2021-04; the code and models became publicly available with the paper (Section 3.2), and the weights were in the `facebookresearch/dino` repository from its first commit, 2021-04-30, on Hugging Face as `facebook/dino-vitb16` in August 2021. The repository's licence changed from CC-BY-NC to Apache 2.0 on 2021-05-13; the licence of the Hugging Face model card is the Apache 2.0 the model card states, which the Hugging Face team wrote rather than the DINO authors.
- The paper reports the backbone's features at 78.2% top-1 on ImageNet in linear evaluation and 76.1% with k-NN (Table 2); the model card states that the released model is the pretrained backbone without fine-tuned heads.