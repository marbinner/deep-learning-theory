---
type: definition
kind: object
family: trained-model
summary: "Microsoft's large BEiT, pretrained by predicting the tokens of masked image patches, on Hugging Face as microsoft/beit-large-patch16-224."
axis: architecture
source: "[[bao2021beit]]"
locator: "Sections 2.2, 2.5, 3.1; Appendix G"
# Release
developer: Microsoft
released: "2021-09-13"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/microsoft/beit-large-patch16-224/raw/main/config.json
# Size
parameters: 304430568
active-parameters:
layers: 24
width: 1024
ffn-width: 4096
head-dimension: 64
attention-heads: 16
key-value-heads: 16
vocabulary: 8192
context-length:
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "2048 images"
precision:
multi-token-prediction:
data: "ImageNet-21k (14 million images, 21,841 classes) at resolution 224×224, then fine-tuned on ImageNet-2012 (1 million images, 1,000 classes) at 224×224 (model card)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**BEiT-L** is Microsoft's large BEiT, the `microsoft/beit-large-patch16-224` checkpoint of the vision transformer pretrained by masked image modeling, a 24-block transformer encoder of width 1024 with 304,430,568 parameters. Each block applies [[Multi-head attention]] with 16 query heads of dimension 64 and, in the released weights, a learned relative position bias on the attention logits in place of absolute position embeddings, then a feed-forward block of width 4096 with the [[GELU]] activation; each sublayer takes a [[Layer normalization (definition)|normalized]] input, and its branch is scaled by a learned LayerScale scalar and joins the residual stream unnormalized by a [[Residual connection]], pre-normalization — not the [[Sandwich normalization]] placement, which adds a further layer normalization at the end of each branch. An input $224\times 224$ image is cut into a $14\times 14$ grid of $16\times 16$ patches, so the encoder reads a sequence of 196 patch vectors and one class token; the released weights take no input–output weight tying. The released checkpoint was pretrained on ImageNet-21k and fine-tuned on ImageNet-2012, as its model card states; the paper pretrains BEiT on ImageNet-1K and reports BEiT-L at 85.2% top-1 on ImageNet-1K at $224^2$ and BEiT384-L at 86.3% at $384^2$ after fine-tuning (Table 1), and the BEiT+ variants, pretrained on ImageNet-22K, at 88.4% at $384^2$ (Appendix B, Table 6).

```quote
We propose a masked image modeling (MIM) task. We randomly mask some percentage of image patches, and then predict the visual tokens that are corresponding to the masked patches. [...] We further scale up BEiT to the large size (same as ViT-L). [...] In addition to using ImageNet-1K for fair comparisons with previous work, we pretrain BEiT on ImageNet-22K to boost performance. We employ the architecture improvements (i.e., LayerScale, and relative position bias) as described in Appendix A, which is denoted as BEiT+ in Table 6 and Table 7.
```

## Remarks

- The numbers of the architecture are those of the released configuration file of `microsoft/beit-large-patch16-224`, which agrees with the paper's Appendix G, Table 12 for the large size: 24 layers, hidden size 1024, feed-forward inner width 4096, 16 attention heads of dimension 64, $16\times 16$ patches, batch size 2048, [[Adam]] with $\beta_1 = 0.9$, $\beta_2 = 0.999$, peak learning rate 1.5e-3, cosine schedule with 10 warmup epochs, weight decay 0.05, stochastic depth 0.1, 800 epochs. The configuration's `vocab_size` is 8192, the size of the visual-token vocabulary of the borrowed image tokenizer, which the paper states as "the vocabulary size of visual tokens is $8192$" (Section 2.5); the entry reads it as `vocabulary`.
- The parameter count is the exact total of the released `pytorch_model.bin`, 304,430,568 float32 parameters, read from the 1,217,722,272 bytes of float32 weight data after subtracting the 24 int64 `relative_position_index` buffers of 310,472 bytes each ($197\times 197$ entries). The paper gives the large size as 307M in Table 1 and as 304M in Appendix D; the exact count of the released tensors is given here, as the [[MiMo-7B]] and [[Command R]] entries give the exact counts of theirs.
- The positional encoding is left empty. The released configuration sets `use_absolute_position_embeddings` false and `use_relative_position_bias` true with `use_shared_relative_position_bias` false, so each of the 24 layers carries its own full $197\times 197$ learned relative position bias on the attention logits, not the bucketed bias of the [[T5 relative position bias]] and not the input embeddings of [[Learned absolute position embeddings]]; the wiki holds no entry for this per-layer, per-head full bias, and the entry leaves `positional-encoding` empty and names the missing entry, as the [[DeBERTa]] and [[GLaM]] entries do for their relative-position schemes. The paper's Section 2.2 instead describes standard learnable 1D position embeddings; the released weights take the relative position bias of the paper's Appendix A, which it uses for the large-scale BEiT+ of Appendix B. The model card's "relative position embeddings (similar to T5)" is the model card's own wording, and the released weights are not bucketed as T5's are.
- The token mixer, the activation, the normalization, the placement and the connection are read from the configuration and from the `transformers` v4.11.0 implementation of the `beit` architecture that the configuration names: the configuration sets `hidden_act` gelu and 16 attention heads for a width of 1024, so the head dimension is 64 and the attention is [[Multi-head attention]] without grouping, with one key and one value projection of the full width, so `key-value-heads` is 16; each `BeitLayer` applies `layernorm_before` before the attention and `layernorm_after` before the feed-forward block, so each sublayer takes a normalized input while its branch joins the residual stream unnormalized after a LayerScale scalar, which is pre-normalization (`norm-placement: pre`), and not the [[Sandwich normalization]] placement of [[Layer normalization (definition)]], which adds a further layer normalization at the end of each residual branch; and the input is a patch-embedding projection plus a learned class token, with no input–output weight tying, so `tied-embeddings` is no. The queries and keys are not normalized before their product, so `qk-norm` is left empty: no source states one. Every layer has the same token mixer, so `layer-pattern` is empty.
- The optimizer, the schedule and the batch size are those of the paper's pre-training setup (Section 2.5) and Appendix G: [[Adam]] with a cosine learning-rate schedule after 10 warmup epochs on a batch of 2048 images. The paper pretrains on ImageNet-1K; the released checkpoint was instead pretrained on ImageNet-21k and fine-tuned on ImageNet-2012, as its model card states, and `data` records what the card discloses. The paper states no total count of pre-training tokens for the large size, so `training-tokens` is empty; the pre-training is measured in images and epochs, not tokens. The configuration's `torch_dtype` of float32 is the storage format of the released weights, not a number format of training, so `precision` is left empty, as the [[DBRX]] and [[Alpaca 7B]] entries leave it.
- The release date is the date the weights and configuration were added to the Hugging Face repository, 13 September 2021, from its commit history; the repository record's creation date of 2 March 2022 is the date of the mirror, not of the release. The licence is the apache-2.0 of the Hugging Face repository, which the model card's front matter names; the licence is the repository's, not the paper's. The arXiv entry 2106.08254 was submitted on 15 June 2021 and last updated on 3 September 2022 (~/papers/2106.08254.record.json); the paper itself states no version history. The note [[bao2021beit]] cites the ICLR 2022 version, the paper as presented at ICLR 2022, whose page (iclr.cc/virtual/2022/poster/6323) names the paper and its four authors; the arXiv record names no venue.
- The post-training is the supervised fine-tuning on ImageNet-2012 that the model card names; it is not an algorithm or loss of the catalogue, so `post-training` is left empty. The model is dense: every parameter acts on every input, and the expert and routing properties are left empty because there is no mixture-of-experts layer.