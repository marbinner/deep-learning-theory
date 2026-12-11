---
type: definition
kind: object
family: trained-model
summary: "Google's sparse mixture-of-experts multimodal Transformer of February 2024, built for contexts of up to ten million tokens."
axis: architecture
source: "[[gemini2024gemini]]"
locator: "Sections 3.1 and 4"
# Release
developer: Google
released: "2024-02"
open-weights:
license:
modalities: [text, image, audio, video, code]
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
context-length: 10000000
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
data: "Multimodal and multilingual web documents and code, with image, audio and video content (Section 4)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemini 1.5 Pro** is a multimodal language model of Google's Gemini 1.5 family, a sparse mixture-of-experts Transformer in which a learned routing function sends each input to a subset of the parameters, so that the total parameter count grows while the number of parameters activated for one input stays constant. It is natively multimodal: a single input sequence interleaves text and code with images, audio and video, and the report describes the model as built to recall and reason over contexts of up to at least ten million tokens. It was trained on multiple 4096-chip pods of Google's TPUv4 accelerators on web documents, code, images, audio and video, then instruction-tuned on paired instructions and responses and further tuned on human preference data.

```quote
Gemini 1.5 Pro is a sparse mixture-of-expert (MoE) Transformer-based model that builds on Gemini 1.0’s (Gemini-Team et al., 2023) research advances and multimodal capabilities. [...] Gemini 1.5 Pro also incorporates a series of significant architecture changes that enable long-context understanding of inputs up to 10 million tokens without degrading performance. [...] Further, since the model is natively multimodal and supports interleaving of data from different modalities, it can support a mix of audio, visual, text, and code inputs in the same input sequence.
```

## Remarks

- The report gives no count of the model's size and no training setting: it gives no parameter count, number of activated parameters, depth, width, feed-forward width, head count, vocabulary size, number of experts, number of training tokens, optimizer, learning-rate schedule, batch size or training precision. Every property of the entry that these would fill is left empty, and empty means that the source does not state it.
- The report calls the model Transformer-based and names neither its attention mechanism nor its normalization, activation function or positional encoding; `token-mixer`, `normalization`, `activation`, `positional-encoding` and `connection` are therefore left empty, although the model is a Transformer.
- The model is a mixture of experts; the report does not give the number of experts, the number that act on one token or the routing rule beyond a learned routing function, so `experts`, `active-experts`, `shared-experts` and `routing` are left empty.
- `context-length` is ten million, the length the report says the architecture changes enable and the long-context evaluations reach (Section 3.1 and Section 5.2.1). The report separately says that Gemini 1.5 models serve 2M+ context (Section 3.3), so ten million is the extent of the architecture and the evaluations, not the served context. The model card in Appendix 12.1 gives the inputs of the released model as video of up to two hours and audio files of up to 22 hours, while the long-context evaluations of Section 5.2.1 reach 10.5 hours of video and 107 hours of audio.
- `released` is February 2024: the report calls the February model the initial release and itself an update of it (Section 2), and its first version is dated 2024-03-08.
- The report is by "Gemini Team, Google" and describes Gemini as a cross-Google effort with members from Google DeepMind, Google Research and other teams (Section 11); `developer` is Google.
- The report does not release the weights, give a licence, or publish a configuration file, so `open-weights`, `license` and `config` are left empty.
- The report gives the pretraining data only as web documents and code with image, audio and video content, in many domains and languages (Section 4); that is what `data` records.