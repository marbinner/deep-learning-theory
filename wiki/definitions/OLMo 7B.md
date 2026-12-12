---
type: definition
kind: object
family: trained-model
summary: "The Allen Institute for AI's 7-billion-parameter dense decoder-only language model of February 2024, on Hugging Face as allenai/OLMo-7B: 32 layers of multi-head attention and SwiGLU, trained on 2.46 trillion tokens of Dolma."
axis: architecture
source: "[[groeneveld2024olmo]]"
locator: "Section 2.1, Table 1; Section 3; Section 4; Appendix A, Table 5"
# Release
developer: "Allen Institute for AI"
released: "2024-02"
open-weights: yes
license: "Apache 2.0"
modalities: text
config: https://huggingface.co/allenai/OLMo-7B/raw/main/config.json
# Size
parameters: 6888095744
active-parameters:
layers: 32
width: 4096
ffn-width: 22016
head-dimension: 128
attention-heads: 32
key-value-heads: 32
vocabulary: 50280
context-length: 2048
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: no
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers: 32
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.46e12
optimizer: "[[AdamW]]"
schedule: "[[Linear decay]]"
batch-size: "2048 sequences of 2048 tokens, about 4M tokens"
precision: [bf16, fp32]
multi-token-prediction:
data: "Dolma, the open corpus of the Allen Institute for AI, of which the 7B run uses a 2T-token sample (the released corpus holds 2,668 billion tokens in 4,367 million documents), trained for 2.46T tokens in all; the model card's date cutoff is February/March 2023"
# Post-training
post-training: ["[[Direct preference optimization]]"]
reasoning-mode: none
distilled-from:
review: draft
---

**OLMo 7B** is the 7-billion-parameter dense decoder-only language model of the Allen Institute for AI, of February 2024, whose weights, training code, training logs, intermediate checkpoints and training data — the Dolma corpus — are open under the Apache 2.0 license. Its 32 blocks of width 4096 hold [[Multi-head attention]] with 32 query heads of dimension 128 and one key and value head per query head, [[RoPE]], and no normalization of the queries and the keys, whose configuration sets `attention_layer_norm` to false, a [[SwiGLU]] feed-forward block of hidden width 22016 — the report states 11,008 as the activation hidden size, and the block projects the width of 4096 to twice that for the gate and up-projection — and [[Layer normalization (definition)]] without an affine transformation, which the report names as the safest option and the fastest compared to the other variants it considered, the parametric layer norm and [[RMSNorm]]; the blocks are wrapped in [[Residual connection]]s, no bias term enters the architecture, and the input and output embeddings of the vocabulary of 50,280 tokens (padded to 50,304 in the embedding matrix) are untied. It was pretrained on 2.46 trillion tokens of Dolma with [[AdamW]] — a warmup of 5,000 steps, then a [[Linear decay]] of the learning rate from a peak of $3 \times 10^{-4}$ down to a tenth of it, gradient clipping at global norm 1.0 — over a constant batch of 2048 sequences of 2048 tokens, about 4M tokens, in mixed precision with the operations outside the softmax in bfloat16 and the softmax, the sharded weights and the optimizer state in full precision; the released weights hold 6,888,095,744 parameters. The report finds that tuning the checkpoint it evaluates a further 1,000 steps on Dolma, with the learning rate linearly decayed to 0, boosts its performance on the perplexity and end-task evaluation suites; the chat variant of the model separately follows instruction finetuning on the Tülu V2 SFT mix and then [[Direct preference optimization]] on distilled preference data.

```quote
No biases. Following LLaMA, PaLM, and others, we exclude all bias terms from our architecture in order to improve training stability. Non-parametric layer norm. We use the non-parametric formulation of layer norm (Ba et al., 2016) in which there is no affine transformation within the norm, i.e., no “adaptive gain" (or bias). We believe this was the safest option and it was also the fastest compared to the other variants we considered: parametric layer norm and RMSNorm (Zhang and Sennrich, 2019). SwiGLU activation function. Like LLaMA, PaLM, and others we use the SwiGLU activation function (Shazeer, 2020) instead of ReLU, and following LLaMA the activation hidden size is approximately $\frac{8}{3}d$, but increased to the closest multiple of 128 (e.g. 11,008 for our 7B model) to improve throughput. [...] Vocabulary. We use a modified version of the BPE-based tokenizer from GPT-NeoX-20B (Black et al., 2022) with additional tokens for masking personal identifiable information (PII). The final vocabulary size is 50,280. However, to maximize training throughput we increase the size of the corresponding embedding matrix in our model to 50,304 to be a multiple of 128.
```

## Remarks

- The parameter count is the exact total of the released safetensors files, read from the header of `allenai/OLMo-7B`'s `model.safetensors` (6,888,095,744 parameters, all F32; the repository's API reports the same number). The report labels the model only as a 7B variant: Table 1 gives its size components — 32 layers, a hidden dimension the table prints as 4086, 32 attention heads — and never an exact count.
- Table 1 of the report prints the hidden dimension of the 7B model as 4086, which no other statement of the report agrees with: Table 5 of Appendix A gives 4096, the `config.json` of the released weights gives `d_model` 4096, and the head dimension of 128 in the entry is the width 4096 over the 32 query heads, as the attention projection of the released weights (12,288 by 4,096, three projections of 4,096 rows) confirms; the entry follows the `config.json`.
- The report states the activation hidden size as approximately $\frac{8}{3}d$ increased to the closest multiple of 128, 11,008 for the 7B model, with the inputs to SwiGLU of dimension $2 \times 11{,}008 = 22{,}016$ (Section 2.1 and its footnote); `ffn-width` follows the released weights, whose feed-forward projection is 22,016 by 4,096 and whose output is 4,096 by 11,008.
- `vocabulary` is the tokenizer's vocabulary, the 50,280 tokens of the report; the embedding matrix is padded to 50,304 for throughput, a multiple of 128 (Section 2.1), and the released embedding tensors are 50,304 by 4,096. The input and output embeddings are separate tensors in the released weights, and Table 1 and Table 5 both record weight tying as no.
- `qk-norm` is no: the `config.json` sets `attention_layer_norm` to false. The report states no normalization of the queries and the keys, one way or the other: its list of changes over the vanilla architecture (Section 2.1) names none, and a list of changes says nothing about what the architecture has.
- `normalization` links [[Layer normalization (definition)]] for the non-parametric variant: the report uses the non-parametric formulation of layer norm, with no affine transformation inside the norm, and names it as the safest option and the fastest of the variants it considered — the parametric layer norm and [[RMSNorm]] (Section 2.1). `norm-placement` is left empty: the report does not say whether the norm stands before or after each sublayer.
- `precision` lists the two formats the report names: the operations outside the softmax run in bfloat16, while the softmax, the sharded model weights and the optimizer state local to each GPU, and the gradient reductions stay in full precision (Section 3.1; Table 5 of Appendix A records the gradient reduction and the optimizer state as FP32).
- `schedule` links [[Linear decay]] for the decay after the warmup: the report warms up the learning rate over 5,000 steps (about 21B tokens) and then decays it linearly down to a tenth of the peak learning rate over the remainder of training (Section 3.2), which the [[Linear decay]] entry does not cover — it decays to zero — so the entry gives the warmup, the peak of $3 \times 10^{-4}$ and the tenth of the peak here. The report finds that tuning the checkpoint it evaluates a further 1,000 steps with the learning rate decayed linearly to 0, and Table 5 of Appendix A records the schedule as linear.
- `released` is "2024-02": the arXiv report was submitted on 1 February 2024, the Hugging Face repository of the weights was created on 9 January 2024 with the model files added on 14 January 2024, and the first public release with the report is of February 2024; the model card gives no release date of its own.
- The report's Table 2 counts the Dolma corpus at 2,668 billion tokens in 4,367 million documents, of which Common Crawl is 2,180 billion (Sections 2.2, 3.3, 4). The report gives no share of Common Crawl in the corpus; the 88.8% it states once is of OLMo's pretraining mix, in the caption of Figure 2 ("perhaps from having 88.8% Common Crawl pretraining data"), beside the 11.2% non-Common-Crawl share it gives for OLMo there. The `data` property names the corpus and its sample, and the model card's date cutoff, February/March 2023 based on the Dolma dataset version, is the card's own statement. The model card rounds the tokens of the main revision to 2.5T; the report states 2.46T for the checkpoint used for evaluating OLMo-7B (Section 4), and the entry follows the report.
- The entry describes the released checkpoint the card lists at revision `main`, which the card calls the base OLMo 7B model and lists at 2.5T tokens, beside the not-annealed revision (`step556000-tokens2460B`) at the same tokens with the learning rate not annealed to 0, a checkpoint at 2T tokens, and the twin trained on the LUMI supercomputer, which the report says reached nearly identical performance by 2T tokens (Section 3.4). The report says nothing of the card's revisions and does not say which of them holds the checkpoint it evaluates; the architecture and the training recipe it describe are those of the model the card releases at `main`. The report's conclusion notes that since the original release the data and training setup improved, with MMLU scores up 24 points to 52% (Section 6), a figure about the improved setup, not about the adaptation of this model.
- `post-training` names [[Direct preference optimization]]: of the two methods of the report's adaptation recipe — instruction finetuning on a mixture of distilled and human-written instruction data (the Tülu V2 SFT mix, Appendix D), then alignment on distilled preference data with DPO (Section 2.3, following [[rafailov2023direct]]) — only the second is an entry of the families the property takes, so the entry names it and describes the first here. On the evaluations, the card's table gives the base model 28.3 on MMLU (5-shot multiple choice), and the report's Table 4 gives the tuned model 46.2 on MMLU at 0-shot.
- `reasoning-mode` is none: the property records whether the model reasons at length before it answers, and no source describes such a mode for this model. The report describes no reasoning mode of OLMo and distills it from no other model; the "8-shot CoT" (GSM8k) and "3-shot CoT" (BBH) of its Table 4 are the few-shot prompting protocols of those evaluations (Appendix E), and the MMLU evaluation uses 0 few-shot examples. The entry records `none` for want of any described mode.
- `multi-token-prediction` is left empty: neither the report nor the model card states whether the model is trained to predict more than the next token; the report describes next-token training instances (Section 3.3) but never says so of the objective.
- The model is dense, not a mixture of experts: every block has one feed-forward block of the model, so `experts`, `active-experts`, `shared-experts` and `routing` are left empty and `dense-layers` is all 32 layers. `layer-pattern` is left empty: Table 5 of Appendix A gives the block type as sequential and describes no pattern of blocks. `active-parameters` is left empty: no source gives a figure for it, and for a dense model every parameter acts on a token.