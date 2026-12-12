---
type: definition
kind: object
family: trained-model
summary: "Google's largest model of the first Gemini generation, a decoder-only multimodal Transformer with a context of 32,768 tokens."
axis: architecture
source: "[[gemini2023family]]"
locator: "Sections 2, 4, 5.1.5 and 6.3; Appendix 10.1"
# Release
developer: Google
released:
open-weights:
license:
modalities: [text, image, audio, video]
config:
# Size
parameters:
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length: 32768
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation:
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization:
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Multimodal and multilingual data from web documents, books and code, with image, audio and video data (Section 4)."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Gemini 1.0 Ultra** is Google's largest model of the first Gemini generation, the family of multimodal models the report of December 2023 describes, and the size the report describes as its most capable: a decoder-only Transformer, like the rest of the family, enhanced with architecture and optimization improvements for stable training at scale and efficient inference on Google's Tensor Processing Units, and trained with a sequence length of 32,768 tokens ([[gemini2023family]], Section 2 and Section 5.1.5). Its pretraining data is multimodal and multilingual — web documents, books and code, with image, audio and video data — and its post-training follows the family's recipe of supervised fine-tuning on demonstration data, a reward model on human feedback data, and reinforcement learning from human feedback (Section 6.3). The report gives no parameter count for Ultra; it names only the sizes of the two Nano models, 1.8B and 3.25B parameters (Table 1 of Section 2).

```quote
Gemini models build on top of Transformer decoders (Vaswani et al., 2017b) that are enhanced with improvements in architecture and model optimization to enable stable training at scale and optimized inference on Google’s Tensor Processing Units. They are trained to support 32k context length, employing efficient attention mechanisms (for e.g. multi-query attention (Shazeer, 2019a)). [...] Gemini is trained jointly across image, audio, video and text data for the purpose of building a model with both strong generalist capabilities across modalities alongside cutting-edge understanding and reasoning performance in each respective domain.
```

## Remarks

- The report states no parameter count for Ultra: the sizes of the two Nano models are given (1.8B and 3.25B parameters, Table 1 of Section 2 and Section 5.1.3) but the counts of Ultra and Pro appear nowhere in it, so `parameters` and `active-parameters` are left empty. The report gives no number of layers, width, feed-forward width, head counts, vocabulary size, number of training tokens, optimizer, learning-rate schedule, batch size or training precision, and no published configuration file; those properties are left empty and empty means the source does not state it.
- `token-mixer` is left empty: the report says the models are trained "employing efficient attention mechanisms (for e.g. multi-query attention)" (Section 2) and "such as multi-query attention" (Appendix 10.1), so multi-query attention is the report's example of the class the models use, not a statement that they use it; no property of the report says which mechanism Ultra's token mixer is. The wiki has a written entry [[Multi-query attention]], but linking it here would state what the source does not.
- `context-length` is 32,768: the models are trained with a sequence length of 32,768 tokens and the report evaluates retrieval over the full context length (Section 5.1.5).
- `released` is left empty: the report gives no release date of its own. Its safety evaluations record red-teaming and external testing on a "December 2023 Gemini API Ultra checkpoint" (Sections 7.4.3.1 and 7.4.4.1), which dates a checkpoint and not a release, and the arXiv date of the first version (2023-12-19) is a submission date.
- `open-weights` is left empty: the report neither publishes the weights nor says that it does not. Section 7.4.4 records only that the external testing groups "weren't given access to the pre-trained model, model weights, or queryable or direct external access to our pre-training data". A search of the report for "licence", "open-weight" and "weights" finds no statement about their publication, so `open-weights`, `license` and `config` are left empty.
- `modalities` is text, image, audio and video: the model card of Appendix 10.1 gives the inputs as text, images, video and audio files, with generated text as the output. The report names code as an evaluation domain (Section 1) and not as a model input, so `code` is not listed.
- `data` records what Section 4 says of the pretraining data: multimodal and multilingual, from web documents, books and code, including image, audio and video data. The report gives no token counts for the mixture.
- `post-training` names [[Reinforcement learning from human feedback]]: the report describes supervised fine-tuning on demonstration data, then a reward model trained on human feedback data, then an RLHF stage (Section 6.3), and the model card adds that the post-training included architectural modifications to support multi-objective reward models for RLHF (Appendix 10.1). The wiki has no entry for supervised fine-tuning or for reward modeling, so those stages are not named as links.
- The report does not distil Ultra from a larger model; the Nano models are the ones distilled from larger models (Table 1 of Section 2), so `distilled-from` is left empty. The report names no reasoning mode, so `reasoning-mode` is left empty.