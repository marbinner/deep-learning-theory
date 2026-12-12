---
type: definition
kind: object
family: trained-model
summary: "Microsoft and NVIDIA's 530-billion-parameter dense autoregressive transformer language model of October 2021, trained on 270 billion tokens, with its weights not released."
axis: architecture
source: "[[smith2022using]]"
locator: "Section 3.2"
# Release
developer: Microsoft and NVIDIA
released: "2021-10-11"
open-weights: no
license:
modalities: text
config:
# Size
parameters: 5.3e11
active-parameters:
layers: 105
width: 20480
ffn-width:
head-dimension:
attention-heads: 128
key-value-heads:
vocabulary:
context-length: 2048
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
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
training-tokens: 2.7e11
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "1920 sequences"
precision: [bf16, fp32]
multi-token-prediction:
data: "15 datasets blended by sampling weights: Books3, OpenWebText2, Stack Exchange, PubMed Abstracts, Wikipedia, Gutenberg (PG-19), BookCorpus2, NIH ExPorter, ArXiv, GitHub and Pile-CC from The Pile; CC-2020-50 and CC-2021-04, RealNews and CC-Stories; 339 billion tokens in total, with 2% held out for validation."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Megatron-Turing NLG 530B** (MT-NLG) is a dense, left-to-right autoregressive transformer language model trained jointly by Microsoft and NVIDIA and reported in [[smith2022using]]; the paper calls it the largest monolithic language model trained at the time, with three times the parameters of GPT-3. It has $5.3\cdot 10^{11}$ parameters in 105 decoder blocks of width 20,480 with 128 attention heads and a sequence length of 2,048, and it was trained for 270 billion tokens on a corpus of 15 datasets totalling 339 billion tokens, with [[Adam]] at a learning rate of $5\cdot 10^{-5}$, one billion tokens of linear learning rate warmup and a [[Cosine decay|cosine decay]] that targets 10% of the rate over 340 billion tokens, a weight decay of 0.1 and a normal initialization of standard deviation $4\cdot 10^{-3}$. It is a left-to-right autoregressive model: it assigns a probability to a text by multiplying, over its positions, the probability of each token given the tokens before it.

```quote
We used the architecture of the transformer decoder [52], which is a left-to-right, autoregressive, generative transformer-based language model, and scaled it up to 530 billion parameters.
The number of layers, hidden dimensions, attention heads are 105, 20480, and 128, respectively. The sequence length is 2048 and the global batch size is 1920. We used 8-way tensor and 35-way pipeline parallelism. The learning rate is $5.0e^{-5}$. We used one billion tokens for linear learning rate warmup. We used cosine decay for the learning rate targeting to reach 10% of its value over 340 billion tokens. Over the first 12 billion tokens, we started at a batch size of 32 and gradually increased the batch size in increments of 32, until we reach the final batch size of 1920.
We used Adam optimizer with $\beta_{1}=0.9$, $\beta_{2}=0.95$, and $\epsilon=10^{-8}$. We clipped the gradient norm at 1.0 and used a weight decay of 0.1. For weight initialization, we used a normal distribution with zero mean and a standard deviation of $4.0e^{-3}$. Our training dataset consists of 339 billion tokens and we trained MT-NLG on 270 billions tokens by blending the 15 training datasets as described above.
```

## Remarks

- The architecture and training numbers are from Section 3.2 of [[smith2022using]]: 105 layers, width 20,480, 128 attention heads, sequence length 2,048, global batch size 1,920, learning rate $5.0\cdot10^{-5}$, one billion warmup tokens, cosine decay to 10% over 340 billion tokens, Adam with $\beta_1=0.9$ and $\beta_2=0.95$, gradient clipping at 1.0, weight decay 0.1, normal initialization with standard deviation $4.0\cdot10^{-3}$, a corpus of 339 billion tokens and 270 billion tokens trained. The paper also sets aside 2% of the data for validation (Section 3.2); Section 4 gives the validation set as 5.5 billion tokens.
- `released` is the publication date of the Microsoft Research Blog post that announced the model, 11 October 2021 ([[MT-NLG announcement]]). The arXiv version of the technical report is dated 28 January 2022, and the announcement that introduced the model is dated 11 October 2021.
- `open-weights` is `no`: the paper publishes no weights, licence or configuration file, and there is no model repository for it on Hugging Face. The licence and `config` are therefore left empty, and no architectural number is taken from a configuration.
- The paper states that the model is a transformer decoder with 128 attention heads, so `token-mixer` names [[Multi-head attention]]. It does not name the feed-forward width, the head dimension, the number of key and value heads, the activation, the normalization, the positional encoding, the residual connection or the vocabulary, so those properties are left empty. The width and head count would give a head dimension of 160, but no source states it.
- The schedule is a linear warmup over one billion tokens followed by cosine decay, which the report describes as `cosine decay` reaching 10% of the rate over 340 billion tokens (Section 3.2); the schedule property names [[Cosine decay]] and the warmup is [[Linear warmup]].
- Training uses mixed precision in 16-bit bfloat on 560 DGX A100 nodes (Section 2.3), with the full-precision master copies that the paper's mixed-precision accounting assumes (Section 2.1.1); `precision` lists both.
- The global batch size is 1,920 sequences: the activation-memory formula of Section 2.1.1 multiplies the batch size by the sequence length, and the paper's arithmetic gives 16.9 TB for $1920 \times 105 \times 2048 \times 20480 \times 2$ bytes; at 2,048 tokens per sequence this is 3,932,160 tokens.
- The 15 datasets and their individual token counts and sampling weights are in Table 1 of [[smith2022using]]. The paper reports the model's validation cross-entropy, its zero-, one- and few-shot results and its social-bias measurements (Sections 4 and 5).
- The paper describes no post-training, reasoning mode or model it was distilled from, and those properties are left empty.
