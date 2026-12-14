---
type: definition
kind: object
family: trained-model
summary: "Meta AI's huge vision transformer pretrained as a masked autoencoder, on Hugging Face as facebook/vit-mae-huge."
axis: architecture
source: "[[he2022masked]]"
locator: "Sections 3, 4.2 and Appendix A.1"
# Release
developer: Meta AI
released: "2022-01-11"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/facebook/vit-mae-huge/raw/main/config.json
# Size
parameters: 632000000
active-parameters:
layers: 32
width: 1280
ffn-width: 5120
head-dimension: 80
attention-heads: 16
key-value-heads: 16
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Sinusoidal positional encoding]]"
qk-norm:
# Feed-forward
activation:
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
batch-size: "4096 images"
precision:
multi-token-prediction:
data: "The ImageNet-1K training set; the paper reports top-1 validation accuracy of a single 224×224 crop (Section 4), with RandomResizedCrop as the augmentation of the pre-training setting of Table 8, the paper's text (Section 4.1) describing the cropping augmentation as including random horizontal flipping."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**MAE ViT-H** is Meta AI's huge vision transformer pretrained as a masked autoencoder, the `facebook/vit-mae-huge` checkpoint of [[he2022masked]]: a 32-block transformer encoder of width 1,280 that reads a 224 by 224 image as a grid of 14 by 14 pixel patches and, during pre-training, sees only the 25% of the patches that are not masked, with [[Multi-head attention]] over 16 heads of dimension 80 and feed-forward blocks of width 5,120, each block a [[Layer normalization (definition)|pre-normalized]] attention and feed-forward pair joined to the residual stream by [[Residual connection|residual connections]], with [[Sinusoidal positional encoding|sine-cosine positional embeddings]] added to the patch embeddings, frozen in the released implementation, and an auxiliary dummy token appended to stand as the class token for downstream training. The masked patches are removed rather than replaced by mask tokens, and a lightweight decoder — 8 blocks of width 512 in the released configuration — takes the encoded patches plus one shared learned mask token per masked patch and reconstructs the pixel values of the masked patches, the loss computed only on the masked patches. The paper's linear-probing table gives the model as 632 M parameters, the rounded count it states; the encoder was pretrained on the ImageNet-1K training set with [[AdamW]] and a [[Cosine decay|cosine schedule]] on batches of 4,096 images, and after pre-training the decoder is discarded and the encoder is fine-tuned on ImageNet-1K, reaching 86.9% top-1 at 224 pixels and 87.8% at 448 pixels (its Table 3 and Section 4.2), the 87.8% the paper states as the best accuracy among methods that use only ImageNet-1K data (its abstract).

```quote
Our MAE masks random patches from the input image and reconstructs the missing patches in the pixel space. [...] Our encoder is a ViT [16] but applied only on visible, unmasked patches. [...] Each mask token [14] is a shared, learned vector that indicates the presence of a missing patch to be predicted. [...] We do self-supervised pre-training on the ImageNet-1K (IN1K) [13] training set.
```

## Remarks

- The architecture numbers are those of the released configuration file of `facebook/vit-mae-huge`: `num_hidden_layers` 32 (the layers), `hidden_size` 1280 (the width), `intermediate_size` 5120 (the feed-forward width), `num_attention_heads` 16, `patch_size` 14 and `image_size` 224, `hidden_act` `gelu`, and a decoder of `decoder_num_hidden_layers` 8, `decoder_hidden_size` 512 and `decoder_intermediate_size` 2048. The configuration has no `num_key_value_heads` key, so the key and value projections are of the full width and `key-value-heads` is 16, one per query head; the head dimension 80 is the width 1280 over the 16 heads, which the configuration does not state separately. The paper's Table 3 names the huge size H/14, 14-pixel patches, which agrees with the configuration's `patch_size`. The configuration's `mask_ratio` is 0.75, the masking ratio of the pre-training task the paper studies (Section 4.1).
- The parameter count is the paper's "632 M" for MAE ViT-H in the linear-probing table of Appendix B (Table 12), written in the property as 632000000, the entry's own expansion of the rounded count; the paper gives no exact count, and the main text reports none for the huge size. The table gives one count per method and model, and does not say whether it counts the encoder alone or the encoder with its decoder; the entry records it as the count of the model the paper probes.
- The `activation` is left empty. The configuration sets `hidden_act` `gelu`, and the `transformers` implementation of the `vit_mae` architecture that the configuration names builds its MLP blocks with that activation, but the paper itself names no activation for the MLP blocks of its encoder or decoder; following the rule that a value no source states is left out, the entry leaves the property empty and names here the configuration key that a reader could read it from. The same reading of the released implementation gives the pre-normalization placement (`norm-placement: pre`), the [[Residual connection]] of every block and the absence of any tying between the patch embedding and the output head, so `tied-embeddings` is left empty as well: the model has no output layer whose weights could be tied, its decoder projecting to pixels rather than to a vocabulary.
- The `positional-encoding` is [[Sinusoidal positional encoding]]: Appendix A.1 states that the MAE adds positional embeddings of the sine-cosine version to both the encoder and the decoder inputs and uses no relative position bias and no layer scaling, and the released weights keep them: the `vit_mae` implementation of the `transformers` library that the configuration names stores the encoder and the decoder position embeddings as frozen parameters (`requires_grad` false), filled with the sine-cosine embedding and never trained. The `qk-norm` is left empty: no source states a normalization of the queries and the keys before their product. The auxiliary dummy token of the encoder input, which Appendix A.1 appends to stand as the class token for downstream training, is a detail of the released implementation that the catalogue's properties do not record.
- The optimizer, the schedule and the batch size are those of the paper's pre-training setting (Appendix A.1, Table 8): [[AdamW]] with base learning rate 1.5e-4, weight decay 0.05, momentum $\beta_1, \beta_2 = 0.9, 0.95$, a [[Cosine decay|cosine]] schedule with 40 warmup epochs, and batches of 4,096 images with RandomResizedCrop augmentation. The paper states Table 8 as the default setting of its ablations on ViT-L, and states no separate recipe for the huge size; the huge-size results of Table 3 use normalized-pixel targets and 1600 pre-training epochs. The entry records Table 8 as the pre-training setting, as the only setting the paper states, and says here what the huge-size results differ in. `training-tokens` is left empty: the pre-training is measured in images and epochs, not in tokens, and the paper states no token count. `precision` is left empty: the paper names no number format of training, and the configuration's `torch_dtype` of float32 is the storage format of the released weights, not a property of the training.
- The release date is the date the weights and configuration were added to the Hugging Face repository, 11 January 2022, from the commit history: the commit titled "First commit" of that date added `pytorch_model.bin`, `config.json` and `preprocessor_config.json` (the repository's root commit, the same day, added `.gitattributes`). The repository record carries a creation date of 2 March 2022, after those commits. The licence is the apache-2.0 that the model card's front matter and the repository tags name. The model card was written by the Hugging Face team, as it states, and names the paper [[he2022masked]] and the repository `facebookresearch/mae` as the source of the release.
- The post-training is the supervised fine-tuning on ImageNet-1K that Section 4.2 reports (end-to-end fine-tuning of the encoder, the decoder discarded); it is not an algorithm or loss of the catalogue, so `post-training` is left empty. The model is dense: every parameter acts on every input, and the expert and routing properties are left empty because there is no mixture-of-experts layer. `multi-token-prediction` is left empty: the paper states no objective that predicts more than the next patch, and the property is about tokens of a sequence model.
