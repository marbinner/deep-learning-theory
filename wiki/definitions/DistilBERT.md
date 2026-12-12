---
type: definition
kind: object
family: trained-model
summary: "Hugging Face's BERT student, pre-trained by knowledge distillation: half the layers of BERT-base, 40% smaller and 60% faster while retaining 97% of its language understanding."
source: "[[sanh2020distilbert]]"
locator: "Section 3"
# Release
developer: Hugging Face
released: "2019-10"
open-weights: yes
license: apache-2.0
modalities: [text]
config: https://huggingface.co/distilbert/distilbert-base-uncased/raw/main/config.json
# Size
parameters: 66e6
layers: 6
width: 768
ffn-width: 3072
attention-heads: 12
vocabulary: 30522
context-length: 512
tied-embeddings: yes
# Attention
token-mixer: ["[[Multi-head attention]]"]
positional-encoding: "[[Learned absolute position embeddings]]"
# Feed-forward
activation: "[[GELU]]"
# Residual stream
normalization: "[[Layer normalization (definition)]]"
connection: "[[Residual connection]]"
# Pretraining
batch-size: "up to 4K examples per batch, with gradient accumulation"
data: "English Wikipedia and Toronto Book Corpus, the corpus of BERT"
# Post-training
distilled-from: "[[BERT]]"
review: draft
---

**DistilBERT** is a general-purpose language representation model, a [[Transformers|Transformer encoder]] of the [[BERT]] family, pre-trained by [[Knowledge distillation|knowledge distillation]] from BERT-base: it keeps the same general architecture as BERT — [[Multi-head attention]] in every block, a [[Residual connection]] around each block, a [[Layer normalization (definition)]] after it and a position-wise feed-forward network of four times the width with the [[GELU]] activation, as described in [[devlin2019bert]] and summarised in the [[BERT]] entry — while the token-type embeddings and the pooler are removed and the number of layers is halved, and the student is initialized from the teacher by taking one layer out of two. Its pre-training minimises a triple loss: the masked language modelling loss of BERT, plus a distillation loss over the temperature-softened outputs of the teacher, plus a cosine loss that aligns the directions of the student's and the teacher's hidden states. The paper reports the released checkpoint as 40% smaller than BERT-base — 66M parameters against 110M — 60% faster at inference on CPU with a batch size of 1 on the STS-B task, and retaining 97% of BERT's language understanding on the GLUE benchmark.

```quote
Student architecture In the present work, the student - DistilBERT - has the same general architecture as BERT. The token-type embeddings and the pooler are removed while the number of layers is reduced by a factor of 2. [...] Student initialization In addition to the previously described optimization and architectural choices, an important element in our training procedure is to find the right initialization for the sub-network to converge. [...] we initialize the student from the teacher by taking one layer out of two. [...] Distillation We applied best practices for training BERT model recently proposed in Liu et al. (2019). As such, DistilBERT is distilled on very large batches leveraging gradient accumulation (up to 4K examples per batch) using dynamic masking and without the next sentence prediction objective. [...] Data and compute power We train DistilBERT on the same corpus as the original BERT model: a concatenation of English Wikipedia and Toronto Book Corpus [...] DistilBERT was trained on 8 16GB V100 GPUs for approximately 90 hours.
```

## Remarks

- The numbers of the size come from the two sources the repository points to, and they agree. The paper reports DistilBERT as 66M parameters (Table 3) with half the layers of BERT-base; the published configuration file `distilbert/distilbert-base-uncased` gives `n_layers = 6`, `dim = 768`, `hidden_dim = 3072`, `n_heads = 12`, `vocab_size = 30522`, `max_position_embeddings = 512` and `tie_weights_ = true`, and the model card counts 66,985,530 parameters for the released weights, which the entry rounds to the paper's 66M. The configuration names its keys differently from the newer models: `dim` is the width, `hidden_dim` the width of the feed-forward layer, `n_layers` the number of blocks and `n_heads` the query heads; key-value heads are not part of this architecture, one key and one value head per query head as in the original Transformer.
- The paper does not state the head dimension; it is $768/12 = 64$ for this architecture, but no source states it, so the entry leaves it out. The configuration gives `sinusoidal_pos_embds = false`: positions are encoded by learned absolute position embeddings, as in the BERT entry, not by the fixed sines and cosines of the original Transformer.
- DistilBERT is not a variant of the [[BERT]] entry in the catalogue: that entry is the released `bert-large-uncased` checkpoint, a different model, so `distilled-from` names it as the teacher without a `variant-of` relation. The teacher of DistilBERT is BERT-base.
- The pre-training data is stated but its size is not: the paper says the corpus is the one of BERT, without a token count, and neither source discloses the number of training tokens, the optimizer, the learning-rate schedule, the batch size in tokens or the training precision; those properties are left out. The batch is stated as "up to 4K examples per batch" with gradient accumulation.
- The release date is the date of the first arXiv version of the paper, 2 October 2019, when the weights were made available; the model card gives no separate release date.
