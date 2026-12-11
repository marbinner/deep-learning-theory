---
type: definition
kind: object
family: trained-model
aliases: [bert-large-uncased, BERT LARGE]
summary: "Google's Bidirectional Encoder Representations from Transformers, a multi-layer bidirectional Transformer encoder pre-trained by masked language modelling and fine-tuned with one added output layer."
source: "[[devlin2019bert]]"
locator: "Section 3"
# Release
developer: Google
released: "2018-10"
open-weights: yes
license: apache-2.0
modalities: [text]
config: https://huggingface.co/google-bert/bert-large-uncased/raw/main/config.json
# Size
parameters: 336e6
layers: 24
width: 1024
ffn-width: 4096
attention-heads: 16
vocabulary: 30522
context-length: 512
# Attention
token-mixer: ["[[Multi-head attention]]"]
positional-encoding: "[[Learned absolute position embeddings]]"
# Feed-forward
activation: "[[GELU]]"
# Residual stream
normalization: "[[Layer normalization (definition)]]"
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3.3e9
optimizer: "[[Adam]]"
schedule: "[[Linear warmup]]"
batch-size: "256 sequences (128,000 tokens)"
data: "BooksCorpus (800M words) and English Wikipedia (2,500M words)"
review: draft
---

**BERT** (Bidirectional Encoder Representations from Transformers) is a multi-layer bidirectional [[Transformers|Transformer encoder]] pre-trained on unlabelled text by masked language modelling — predicting a random 15% of the tokens of each sequence from their whole context — and next-sentence prediction, and then fine-tuned with one additional output layer for a range of tasks. This entry is the `bert-large-uncased` checkpoint, the larger of the two sizes the paper reports, which it gives as $L = 24$ blocks, hidden size $H = 1024$ and 16 attention heads, with a feed-forward/filter size of $4H = 4096$ and 340M parameters. The bidirectional self-attention of each block lets every token condition on both its left and its right context at every layer, which is what sets it apart from the left-to-right encoder of GPT.

```quote
BERT's model architecture is a multi-layer bidirectional Transformer encoder based on the original implementation described in Vaswani et al. (2017) and released in the tensor2tensor library. [...] Critically, however, the BERT Transformer uses bidirectional self-attention, while the GPT Transformer uses constrained self-attention where every token can only attend to context to its left.
```

## Remarks

> [!notation]
> - $\beta_1$ — the decay rate of the average of the gradient.
> - $\beta_2$ — the decay rate of the average of the squared gradient.

- The numbers of the size come from the two sources the repository points to, and they agree. The paper reports BERT_LARGE as 24 layers, hidden size 1024, 16 heads and 340M parameters (Section 3); the published configuration file `google-bert/bert-large-uncased` gives `num_hidden_layers = 24`, `hidden_size = 1024`, `intermediate_size = 4096`, `num_attention_heads = 16`, `vocab_size = 30522` and `max_position_embeddings = 512`. The Hugging Face model card says "24-layer, 1024 hidden dimension, 16 attention heads, 336M parameters", the 336M being the count for this released checkpoint, while the paper's 340M is the rounded figure of the model as it describes it.
- The paper describes the tokenizer as WordPiece with a 30,000-token vocabulary; the released checkpoint's configuration gives `vocab_size = 30522`, and the entry takes the configuration's number, the vocabulary of the released weights.
- BERT's architecture is that of a Transformer encoder, with [[Multi-head attention]] in every block, [[Layer normalization (definition)]] after each block, a [[Residual connection]] around it, and a position-wise feed-forward network of width $4H$ with the [[GELU]] activation; positions are told by learned absolute position embeddings. The pre-training uses [[Adam]] with a learning rate of 1e-4, $\beta_1 = 0.9$, $\beta_2 = 0.999$ and L2 weight decay of 0.01, a learning-rate warmup over the first 10,000 steps and linear decay after it, on a batch of 256 sequences (128,000 tokens) for 1,000,000 steps, on 16 Cloud TPUs.
- The source does not disclose whether the input and output embeddings share their weights, the training precision, or any post-training method beyond fine-tuning; those properties are left out.