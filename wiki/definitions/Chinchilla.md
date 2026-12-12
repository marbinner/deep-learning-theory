---
type: definition
kind: object
family: trained-model
summary: "DeepMind's autoregressive transformer language model of March 2022, trained to be compute-optimal: 70 billion parameters on 1.4 trillion tokens at Gopher's compute budget, with the weights not released."
axis: architecture
source: "[[hoffmann2022training]]"
locator: "Section 4.1, Table 4, Table A1 and Table A8"
# Release
developer: DeepMind
released: "2022-03"
open-weights: no
modalities: [text]
# Size
parameters: 7e10
layers: 80
width: 8192
ffn-width: 32768
head-dimension: 128
attention-heads: 64
vocabulary: 32000
# Attention
# Feed-forward
# Residual stream
# Pretraining
training-tokens: 1.4e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "1.5M -> 3M tokens"
precision: [bf16, fp32]
data: "MassiveText: MassiveWeb 45%, Books 30%, C4 10%, News 10%, GitHub 4%, Wikipedia 1%, by sampling proportion"
# Post-training
review: draft
---

**Chinchilla** is an autoregressive transformer language model trained by DeepMind and reported in [[hoffmann2022training]] as a test of the compute-optimal scaling that paper estimates: for the compute budget used to train Gopher, the paper predicts an optimal model four times smaller, trained on four times as many tokens. It has $7\cdot 10^{10}$ parameters in 80 layers of width 8192, with 64 attention heads, a key/value size of 128, a feed-forward width of 32768, and is pretrained on 1.4 trillion tokens of the MassiveText corpus with [[AdamW]] under a [[Cosine decay|cosine]] schedule that decays the learning rate tenfold over the run, the batch size rising from 1.5M to 3M tokens midway through. The paper reports that it outperforms Gopher (280B), GPT-3 (175B), [[Jurassic-1]] (178B) and [[Megatron-Turing NLG 530B|Megatron-Turing NLG (530B)]] on a large range of downstream evaluation tasks, reaching 67.6% average 5-shot accuracy on MMLU. Its weights were not released.

```quote
Based on our analysis in Section 3, the optimal model size for the Gopher compute budget is somewhere between 40 and 70 billion parameters. We test this hypothesis by training a model on the larger end of this range—70B parameters—for 1.4T tokens, due to both dataset and computational efficiency considerations. In this section we compare this model, which we call Chinchilla, to Gopher and other LLMs. Both Chinchilla and Gopher have been trained for the same number of FLOPs but differ in the size of the model and the number of training tokens.
```

## Remarks

- The source writes the width `d_model` (which Table 4's caption calls the bottleneck activation size), the feed-forward width `ffw_size` (Table 4 sets it to $4\times\mathrm{d}_{\textrm{model}}$), the vocabulary size in the model card (Appendix I), and the batch size in tokens in Table 4. Table 4's "Key/Value Size" column gives 128 for Chinchilla, and Appendix F's FLOP formula uses a single `key_size` multiplied by `num_heads` in every attention term; the source nowhere says what the column measures beyond that, and states no separate count of key/value heads, so the property `key-value-heads` is left empty.
- The report says Chinchilla "uses the same model architecture and training setup as Gopher with the exception of the differences listed" in Section 4.1 — the training data subset proportions, the [[AdamW]] in place of Adam, the tokenizer without NFKC normalisation, and a float32 copy of the weights in the distributed optimiser state (Section 4.1); Appendix G returns to the optimiser and the optimiser state. The report does not name its normalization layers, activation, positional encoding, token mixer, connections, context length or tied embeddings; the Gopher paper it refers to is cited in the wiki as [[rae2021scaling]], whose note gives RMSNorm, a relative positional encoding, a 2,048-token context and a 32,000-token SentencePiece vocabulary, so those properties could be filled from it, but this entry leaves them out because the Chinchilla report itself does not name them.
- The schedule: the source sets the cosine cycle length to the number of training steps and decays the learning rate by a factor of ten over the run (Section 3.1 and Appendix B), and Table 4 gives the maximum learning rate as $1\times 10^{-4}$.
- The forward and backward passes run in bfloat16, while the distributed optimiser state keeps a float32 copy of the weights (Section 4.1); the `precision` property lists both.
- The model card (Table A8) gives the model date as March 2022 and says the authors "will not make this model available publicly", which is why `open-weights` is no and there is no licence or configuration file.
- The MMLU number appears twice in the source: 67.5% in the abstract and 67.6% in Table 6 and Section 4.2.2.
