---
type: definition
kind: object
family: trained-model
summary: "Google's family of Transformer-based dialog language models of 2022, 2B to 137B parameters, pretrained on public dialog data and web text and fine-tuned for quality, safety and groundedness; the weights were never released."
axis: architecture
source: "[[thoppilan2022lamda]]"
locator: "Abstract; Sections 1, 3, 6 and 7; Appendices D and E"
# Release
developer: Google
released: "2022-01"
open-weights: no
license:
modalities: text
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
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[T5 relative position bias]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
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
batch-size: "256K tokens (the same for every size)"
precision:
multi-token-prediction: no
data: "1.56T words of public dialog data and other public web documents, called Infiniset: 50% dialogs from public forums, 12.5% C4, 12.5% code documents, 12.5% English Wikipedia, 6.25% English web documents and 6.25% non-English web documents, over 90% of it English; tokenized with SentencePiece into 2.81T BPE tokens of a 32K vocabulary."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**LaMDA** is Google's family of Transformer-based neural language models specialized for open-ended dialog, of 2B, 8B and 137B parameters, pretrained to predict the next token on 1.56T words of public dialog data and other public web documents ([[thoppilan2022lamda]], Abstract and Section 3). The largest model is a decoder-only Transformer of 64 layers, width 8192 and feed-forward width 65536, with 128 heads of key and value dimension 128, [[T5 relative position bias|relative attention as in T5]] and a [[GeGLU]] activation (the paper's reference [93] is Shazeer 2020, which defines it) (Section 3). The paper gives the name LaMDA to the model that has been through two further fine-tunings on crowdworker-annotated data: the first trains the model as a discriminator of sensibleness, specificity, interestingness and safety, whose scores filter candidate responses below a safety threshold and re-rank the rest, and fine-tunes the model to generate on dialog turns filtered this way out of the pretraining data; the second fine-tunes it to call a toolset — an information retrieval system, a calculator and a translator — and to rewrite its responses from the snippets the tools return, which is what the paper calls grounding (Sections 6 and 7). Scaling alone improves dialog quality and groundedness but improves safety little, while the fine-tunings, on less than 0.001% of the pretraining data, improve all of the paper's metrics (Sections 7 and 9).

```quote
We present LaMDA: Language Models for Dialog Applications. LaMDA is a family of Transformer-based neural language models specialized for dialog, which have up to 137B parameters and are pre-trained on 1.56T words of public dialog data and web text. While model scaling alone can improve quality, it shows less improvements on safety and factual grounding.
```

## Remarks

- The paper gives the architecture of the largest model only (Section 3): 137B non-embedding parameters, 64 layers, a model width of 8192, a feed-forward width of 65536, 128 heads and a key and value dimension of 128. Table 27 (Appendix D) adds the two smaller sizes: 2B with 10 layers and 2560 units, 8B with 16 layers and 4096 units. The size properties are left empty because the entry describes the family and their values differ across the three sizes; Table 27 gives them side by side.
- `parameters` is left empty: the paper's 137B counts only the non-embedding parameters of the largest model, and it gives no total for any size.
- The paper does not state the context length, the vocabulary size beyond "32K tokens" (Section 3), whether the input and output embeddings are tied, the normalization layers or their placement, the residual connections by name, the dropout, the optimizer, the learning-rate schedule, the training precision or the number of pretraining tokens (2.81T BPE tokens were seen; the number of epochs is not stated). Those properties are left empty.
- The paper says the attention is "relative attention as described in T5" (Section 3), so `positional-encoding` names [[T5 relative position bias]], the entry of that family for the scheme T5 uses; the paper does not describe the scheme further, so no more is claimed here.
- The paper gives the feed-forward activation as "gated-GELU activation as described in Raffel et al. [93]" (Section 3), but its reference [93] is Noam Shazeer, "Glu Variants Improve Transformer" (arXiv:2002.05202), the paper that defines [[GeGLU]]; the activation belongs to [[shazeer2020glu]], not to [[raffel2020exploring]], which the paper cites for the relative attention as reference [11] and which uses a ReLU feed-forward itself. The entry links [[GeGLU]], whose source is [[shazeer2020glu]].
- `multi-token-prediction` is `no`: the model was pretrained to predict the next token in the corpus (Section 3).
- `batch-size` is 256K tokens per batch for every size (Section 3; Table 27, Appendix D). The pretraining ran on 1024 TPU-v3 chips for about 57.7 days for the largest model and on 64 chips for the two smaller ones (Section 3; Table 27).
- `released` is "2022-01", the month the paper first appeared on arXiv (2022-01-20); the paper gives no separate release date. `open-weights` is `no`: the paper publishes no weights and no configuration file. `config` is left empty for the same reason.
- `post-training` is left empty: the two fine-tunings of Section 6 are supervised fine-tunings on crowdworker-annotated data and on tool-call data, and the wiki has no entry of the families `rl-algorithm` or `loss` that the property takes for them; the T5 entry leaves the property empty for the same reason. The fine-tuned model of the paper is the entry itself: the paper defines LaMDA as the model that incorporates all the fine-tunings (Section 7), so the pre-trained model "PT" is a stage of this entry and not a separate one.
- The paper also adapts the models to the two application domains it studies, education and music recommendation, by preconditioning them on a few turns of role-specific dialog at inference time (Section 8); this changes no weights, and no property names it.
- The paper's data property is the composition of the pretraining corpus Infiniset (Appendix E), which the paper calls "a combination of dialog data from public dialog data and other public web documents"; the sentence of the appendix is quoted as it stands there.
