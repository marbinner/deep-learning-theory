---
type: definition
kind: object
family: trained-model
summary: "Google's A Lite BERT, a Transformer encoder that factorizes its vocabulary embedding and shares all parameters across layers, on Hugging Face as albert/albert-xxlarge-v2."
axis: architecture
source: "[[lan2020albert]]"
locator: "Section 3.1"
# Release
developer: Google
released: "2019-10"
open-weights: yes
license: apache-2.0
modalities: [text]
config: https://huggingface.co/albert/albert-xxlarge-v2/raw/main/config.json
# Size
parameters: 223180256
active-parameters:
layers: 12
width: 4096
ffn-width: 16384
head-dimension: 64
attention-heads: 64
key-value-heads:
vocabulary: 30000
context-length: 512
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[LAMB]]"
schedule:
batch-size: "4096 sequences"
precision:
multi-token-prediction:
data: "BookCorpus and English Wikipedia (about 16 GB of uncompressed text), with the additional data of XLNet and RoBERTa for the final models"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ALBERT** (A Lite BERT) is a [[Transformers|Transformer]] encoder for pre-trained language representations, built on [[BERT]], that reduces the number of parameters in two ways. First, its vocabulary embedding is factorized: instead of one matrix of $V$ rows and $m$ columns, where $V$ is the vocabulary size and $m$ the width, the hidden size, it uses a matrix of $V$ rows and $E$ columns followed by one of $E$ rows and $m$ columns, which reduces the embedding parameters from $O(Vm)$ to $O(VE+Em)$, where $E$ is the embedding size, 128 in the reported models. Second, all parameters are shared across the $L$ blocks, so the parameter count does not grow with depth. The backbone is a transformer encoder with [[GELU]] nonlinearities, a feed-forward width of $4m$ and $m/64$ attention heads, pre-trained on masked language modelling and a sentence-order prediction loss, which replaces BERT's next-sentence prediction by asking whether two consecutive segments have been swapped. This entry takes the released `albert/albert-xxlarge-v2` checkpoint: 12 blocks of width 4096, 64 attention heads, a feed-forward width of 16384, an embedding size of 128, a 30,000-token SentencePiece vocabulary and 512 positions, with 223,180,256 parameters. The paper reports that the xxlarge configuration reaches state-of-the-art scores on GLUE, SQuAD and RACE with fewer parameters than BERT-large.

```quote
The backbone of the ALBERT architecture is similar to BERT in that it uses a transformer encoder (Vaswani et al., 2017) with GELU nonlinearities (Hendrycks & Gimpel, 2016). [...] Therefore, for ALBERT we use a factorization of the embedding parameters, decomposing them into two smaller matrices. Instead of projecting the one-hot vectors directly into the hidden space of size $H$, we first project them into a lower dimensional embedding space of size $E$, and then project it to the hidden space. [...] The default decision for ALBERT is to share all parameters across layers.
```

> [!notation]
> - $V$ — the vocabulary size.
> - $E$ — the size of the factorized vocabulary embedding.

## Remarks

- The paper's Table 1 gives the xxlarge configuration as 235M parameters, 12 layers, a hidden size of 4096 and an embedding size of 128, and the text of Section 3.2 gives 233M. The published configuration of `albert/albert-xxlarge-v2` gives `num_hidden_layers = 12`, `hidden_size = 4096`, `intermediate_size = 16384`, `num_attention_heads = 64`, `embedding_size = 128`, `vocab_size = 30000` and `max_position_embeddings = 512`; the entry takes the architectural numbers from it. The model card of the checkpoint gives 223M parameters, and its safetensors metadata counts 223,180,256; the entry takes that count, the count of the released weights, over the paper's rounded 235M.
- The paper writes `H` for the hidden size, which this note writes $m$, and derives the feed-forward width $4H$ and the number of attention heads $H/64$ from it. The configuration names `gelu_new`, the tanh approximation of the Gaussian error linear unit, while the paper says GELU; the entry links to [[GELU]]. The paper describes the backbone only as the transformer encoder of BERT, so the entry takes the layer normalization, the residual connections and the learned absolute position embeddings from that backbone, and the 512 positions from the configuration; it does not state where the normalization stands.
- The entry's release date is that of the second version of the paper, 23 October 2019, which first announces the code and the pre-trained models; the first version of 26 September 2019 does not. The released checkpoint is the second version of the xxlarge model, which the model card says differs from the first in dropout rates, additional training data and longer training; the card gives no date of its own.
- The paper does not state whether the input and output embeddings share their weights, how many tokens the models were trained on, the learning-rate schedule, the training precision, or whether queries and keys are normalized; those properties are left out.
