---
type: definition
kind: object
family: trained-model
summary: "OpenAI's contrastive image-text model of 2021 with a large vision transformer, on Hugging Face as openai/clip-vit-large-patch14."
axis: architecture
source: "[[radford2021learning]]"
locator: "Sections 2.3-2.5 and Appendix F for the objective, the architectures and the training; the model card and the configuration of the released weights (`config`) for the release and the architecture numbers"
# Release
developer: OpenAI
released: "2022-01"
open-weights: true
license:
modalities: [text, image]
config: https://huggingface.co/openai/clip-vit-large-patch14/raw/main/config.json
# Size
parameters: 427616847
active-parameters:
layers: 24
width: 1024
ffn-width: 4096
head-dimension:
attention-heads: 16
key-value-heads:
vocabulary: 49408
context-length: 77
tied-embeddings: true
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule: "[[Cosine decay]]"
batch-size: "32,768 pairs"
precision:
multi-token-prediction:
data: "WIT, 400 million (image, text) pairs collected from the internet from a variety of publicly available sources, built by searching a list of 500,000 queries and class-balanced to at most 20,000 pairs per query, with a total word count similar to WebText; the model card names pre-existing image datasets such as YFCC100M among the sources."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**CLIP ViT-L-14** is OpenAI's contrastive image-text model of 2021, the large vision transformer of the CLIP family: an image encoder and a text encoder trained from scratch to predict which caption goes with which image among the pairings of a batch, by a symmetric cross entropy loss over the cosine similarities of their embeddings ([[radford2021learning]], Section 2.3). The released weights on Hugging Face as `openai/clip-vit-large-patch14` pair a 24-layer vision transformer of width 1,024 that reads a 224 by 224 pixel image as 14-pixel patches, with [[Multi-head attention]] over 16 heads and [[GELU|quick-GELU]] feed-forward blocks of width 4,096, and a 12-layer text transformer of width 768 with 12 heads, a vocabulary of 49,408 byte-pair tokens and a context of 77 tokens; both towers carry [[Layer normalization (definition)|layer normalization]], and as the transformers implementation builds both towers, blocks joined by [[Residual connection|residual connections]], and [[Learned absolute position embeddings]], and each projection maps its representation into a shared 768-dimensional embedding space where the learned temperature scales the similarity of the two embeddings. The released weights hold 427,616,847 parameters in all, 303,180,033 in the image tower, 123,060,557 in the text tower and the rest in the two projections and the learned logit scale, and the model card of the repository says the ViT-L/14 was released in January 2022 in the staged release of the CLIP models. The paper trains this architecture for 32 epochs on its 400-million-pair dataset WIT with Adam and decoupled weight decay, a [[Cosine decay|cosine schedule]], a batch size of 32,768 pairs and mixed precision, then pre-trains the ViT-L/14 for one more epoch at 336 pixels; the model the paper reports as "CLIP" is that 336-pixel variant, and this entry describes the 224-pixel weights the repository releases.

```quote
Given a batch of $N$ (image, text) pairs, CLIP is trained to predict which of the $N\times N$ possible (image, text) pairings across a batch actually occurred. [...] We optimize a symmetric cross entropy loss over these similarity scores.
```

> [!notation]
> - $N$ — the number of (image, text) pairs of one training batch.

## Remarks

- The entry describes the weights that the repository `openai/clip-vit-large-patch14` releases, which the model card says came out in the staged release of January 2022 ("in January 2022, the RN50x64 and ViT-L/14 models were released"); the paper itself describes the ViT-L/14 trained at 224 pixels for 32 epochs and then one further epoch at 336 pixels, and says the model it reports as "CLIP" is the 336-pixel variant ViT-L/14@336px (Section 2.5). The `released` property is the month the model card gives for this variant, and the card's "Model Date: January 2021" is the date of the CLIP models as a family, not of this one.
- The architecture numbers are those of the configuration file of the released weights: `vision_config` gives `hidden_size` 1,024 (the width), `intermediate_size` 4,096 (the feed-forward width), `num_hidden_layers` 24 (the blocks), `num_attention_heads` 16, `patch_size` 14, `image_size` 224, `hidden_act` `quick_gelu` and `layer_norm_eps` $10^{-5}$; `text_config` gives `hidden_size` 768, `intermediate_size` 3,072, `num_hidden_layers` 12, `num_attention_heads` 12, `vocab_size` 49,408, `max_position_embeddings` 77, `tie_word_embeddings` true, `hidden_act` `quick_gelu` and the same `layer_norm_eps`; the top level gives `projection_dim` 768 and `logit_scale_init_value` 2.6592. The paper's Table 20 gives the ViT-L/14 the same numbers: 24 layers of width 1,024 with 16 heads on the vision side, 12 layers of width 768 with 12 heads on the text side, embedding dimension 768, input resolution 224 and learning rate $4\times 10^{-4}$, and Appendix F gives the vocabulary 49,408, batch size 32,768, 32 epochs, weight decay 0.2, warm-up 2,000 iterations, Adam $\beta_{1}$ 0.9, $\beta_{2}$ 0.98 and $\varepsilon$ $10^{-6}$ for the ViT. Where the two sources say different things the entry follows the configuration, which describes the released weights: the paper's Section 2.4 describes the base text encoder as 512-wide with 8 heads and a 49,152-token vocabulary, while the released weights and Table 20 give 768 and 12 heads and 49,408 tokens, the width scaled up with the ResNet as Section 2.4 says was done for the larger models.
- The entry takes the vision tower for `layers`, `width`, `ffn-width`, `attention-heads` and `head-dimension`, the tower that gives the model its name; the text tower's 12 layers of width 768 and 12 heads are named in the body, and the single number of each property cannot hold both towers. `head-dimension` is left empty because no source states it: the width 1,024 over 16 heads gives 64, and the text tower's 768 over 12 gives 64 as well, but the property is one number and no source names it. `key-value-heads` is left empty because the released weights give the query, key and value projections the same width, so every head is a key and value head, and no source states the property.
- The parameter count 427,616,847 is the sum over the shapes in the safetensors header of the released checkpoint: 303,180,033 in the image tower (the patch embedding, the 24 blocks and the final layer normalization), 123,060,557 in the text tower (the token and position embeddings, the 12 blocks and the final layer normalization), 589,824 in the text projection, 786,432 in the visual projection and one parameter, the learned logit scale. The two tower sums include the two `position_ids` buffers of the released checkpoint, 77 and 257 integer elements between them, which hold no trainable weight; the five sums together are the exact total. The model page rounds it to 0.4B, and the entry gives the exact total.
- The `token-mixer` links [[Multi-head attention]]: the released weights give both towers self-attention with separate query, key, value and output projections of the same width, and the paper says the text encoder uses masked self-attention (Section 2.4) while the vision tower follows the Vision Transformer implementation (Section 2.4). The paper does not name the attention of the vision tower beyond that; the released weights are the source for its shape.
- The `positional-encoding` links [[Learned absolute position embeddings]]: the released weights hold a `position_embedding.weight` of shape 77 by 768 for the text tower and a learned positional embedding for the image tower's 257 patches, and the paper says the ViT follows the Vision Transformer implementation with an added layer normalization over the combined patch and position embeddings (Section 2.4), which is the learned positional embedding of that implementation.
- The `activation` is left empty: the configuration names `quick_gelu`, the tanh approximation $x\,\operatorname{sigm}(1.702x)$ that the transformers implementation uses for it, and the wiki has no entry of the activation family for that function; the [[GELU]] entry is the exact Gaussian error linear unit, which `quick_gelu` approximates, and the entry does not link a property to a note that defines a different function. The body names the activation as quick-GELU.

> [!notation]
> - $\operatorname{sigm}$ — the logistic sigmoid function, $\operatorname{sigm}(x) = 1/(1+\mathrm{e}^{-x})$.
> - $\varepsilon$ — the epsilon of the Adam optimizer of the ViT training, $10^{-6}$.
- The `normalization` links [[Layer normalization (definition)]]: both towers carry layer normalization, the paper says the ViT adds one over the combined patch and position embeddings (Section 2.4), and the released weights hold `layer_norm` weights in every block of both towers plus the final norms, with `layer_norm_eps` $10^{-5}$. `norm-placement` is left empty: the paper does not say where the normalization stands relative to each block, and the configuration records no placement.
- The `connection` links [[Residual connection]]: the released weights hold no separate residual tensors, and the transformers implementation of both towers adds each block's output to its input; the paper does not name residual connections, so the property rests on the released weights and their implementation.
- The `optimizer` is left empty: the paper says the training uses "the Adam optimizer with decoupled weight decay regularization" (Section 2.5), which is the recipe of [[AdamW]], but the wiki's [[AdamW]] entry defines the weight decay applied to the parameters directly, and the paper's own words name Adam and the decoupled regularization separately; the entry does not link a property to a note whose definition the source does not state word for word. The body names the recipe. `schedule` links [[Cosine decay]]: the paper says the learning rate is decayed "using a cosine schedule" (Section 2.5), which is the rule that entry defines.
- The `precision` is left empty: the paper says mixed precision was used to accelerate training and save memory (Section 2.5) but does not name the number formats, and the configuration's `torch_dtype` is `float32`, the precision of the released weights rather than of training. `batch-size` gives the batch of 32,768 pairs of Section 2.5 and Appendix F with its unit; the property takes text, and no source states the number of tokens.
- `training-tokens` is left empty: the paper gives the dataset as 400 million (image, text) pairs and no token count, and the card names the sources of the pairs (crawled websites and pre-existing image datasets such as YFCC100M) without a count of tokens.
- `license` is left empty: the official repository carries the MIT licence text over its code, but neither the paper, the model card nor the configuration names a licence for the weights, and the model card says the dataset itself will not be released; the entry does not extend the code's licence to the weights without a source that says so.
- The model is dense: it has no mixture-of-experts layer, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty. The card states no post-training method for the released weights, no reasoning mode and no distillation source, so `post-training`, `reasoning-mode` and `distilled-from` are left empty. The model is trained to predict which caption pairs with which image, not to predict the next token, so `multi-token-prediction` is left empty. `tied-embeddings` is true: the configuration says so and the released weights hold one token-embedding tensor used as both the input and the output embedding of the text tower.
- The vision tower is not an entry of the catalogue, written or planned, and the wiki has no other entry for a dual-encoder image-text model; the body names both. The paper's own zero-shot classifier reads the cosine similarity of the two embeddings scaled by the learned temperature (Section 3.1.2), and the released weights hold that temperature as the single parameter `logit_scale`, initialized at the configuration's `logit_scale_init_value` 2.6592. Raising $\mathrm{e}$ to that power gives $14.3$, which is $1/0.07$: the number Section 2.5 gives as the temperature's initialization "the equivalent of 0.07". The identity $\mathrm{e}^{2.6592} \approx 14.3 \approx 1/0.07$ is the entry's own computation joining the two sources; no source states it.