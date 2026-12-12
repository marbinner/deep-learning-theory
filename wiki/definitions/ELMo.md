---
type: definition
kind: object
family: trained-model
summary: "The Allen Institute for Artificial Intelligence's 2018 contextual word representations, computed as a task-specific weighted sum of the internal states of a two-layer bidirectional LSTM language model."
axis: architecture
source: "[[peters2018deep]]"
locator: "Section 3.2 and Eq. (1)"
# Release
developer: Allen Institute for Artificial Intelligence
released:
open-weights: yes
license:
modalities: [text]
config: https://huggingface.co/hsxjzy/elmo_2x4096_512_2048cnn_2xhighway_5.5B/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 2
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length:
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
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: no
data: "the 1B Word Benchmark, about 30 million sentences"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ELMo** (Embeddings from Language Models) is a contextual word representation of 2018: the representation of a token is a function of the whole sentence, computed from the internal states of a two-layer bidirectional language model (biLM) that was pre-trained on the [[One Billion Word Benchmark]]. For a sequence of $N$ tokens with token $u_k$ at position $k$, an $L$-layer biLM gives the $2L+1$ vectors of its token layer and of the forward and backward output of each LSTM layer, which this note writes $h_{k,j}$ for layer $j$, and a downstream model combines them with weights $s_j$ that are normalized over the layers by a softmax and a scale $\gamma$:

$$\mathrm{ELMo}_k = \gamma \sum_{j=0}^{L} s_j h_{k,j}.$$

The released biLM has $L = 2$ layers of 4096 LSTM units with 512-dimensional projections, a [[Residual connection]] from the first layer to the second, and a purely character-level input — character n-gram convolutions with 2048 filters, two highway layers and a linear projection to 512 dimensions — so that a token outside any vocabulary also has a representation.

```quote
ELMo is a task specific combination of the intermediate layer representations in the biLM. [...] For inclusion in a downstream model, ELMo collapses all layers in $R$ into a single vector, $\mathbf{ELMo}_{k}=E(R_{k};\mathbf{\Theta}_{e})$. In the simplest case, ELMo just selects the top layer, $E(R_{k})=\mathbf{h}^{LM}_{k,L}$, as in TagLM (Peters et al., 2017) and CoVe (McCann et al., 2017). More generally, we compute a task specific weighting of all biLM layers:

$$\mathbf{ELMo}^{task}_{k}=E(R_{k};\Theta^{task})=\gamma^{task}\sum_{j=0}^{L}s^{task}_{j}\mathbf{h}^{LM}_{k,j}.$$

(1)

In (1), $\mathbf{s}^{task}$ are softmax-normalized weights and the scalar parameter $\gamma^{task}$ allows the task model to scale the entire ELMo vector. $\gamma$ is of practical importance to aid the optimization process (see supplemental material for details).
```

## Remarks

> [!notation]
> - $N$ — the number of tokens in a sequence.
> - $u_k$ — the token at position $k$ of a sequence.
> - $h_{k,j}$ — the representation of token $k$ at biLM layer $j$: the token layer at $j = 0$, and the concatenation of the forward and backward LSTM outputs at $j = 1, \dots, L$.
> - $s_j$ — the task's weight of biLM layer $j$, normalized over the layers by a softmax.
> - $\gamma$ — the scalar that the task model learns to scale the combined ELMo vector.
> - $\mathrm{ELMo}_k$ — the ELMo representation of token $k$ that the downstream model uses.

- The numbers of the architecture come from the published configuration file of the checkpoint `elmo_2x4096_512_2048cnn_2xhighway_5.5B`, whose keys are `lstm.n_layers = 2`, `lstm.dim = 4096`, `lstm.projection_dim = 512` and `lstm.use_skip_connections = true`, and whose `char_cnn` group gives `n_highway = 2`, `embedding.dim = 16`, `n_characters = 262`, `max_characters_per_token = 50` and the seven convolution widths from 1 to 7 with 32, 32, 64, 128, 256, 512 and 1024 filters, 2048 in all. The paper agrees: it gives $L=2$ biLSTM layers with 4096 units and 512 dimension projections, a residual connection from the first to the second layer, 2048 character n-gram convolutional filters, two highway layers and a projection to 512 dimensions (Section 3.4). The configuration describes the released weights and is used here; the repository that holds it is a mirror of the checkpoint and has no model card of its own.
- `layers` is 2, the number of biLSTM layers; the biLM gives three layers of representation for each token, the token layer and the two biLSTM layers, as the paper says. `width` is left empty: the paper describes no residual stream, and the biLSTM's 4096 units with 512-dimensional projections are not a width in the sense the property gives.
- `token-mixer` is left empty because the wiki has no entry for a bidirectional LSTM, written or planned; this entry would link to one. A bidirectional LSTM is the mechanism that mixes each token with its left and right context over the whole sequence. `positional-encoding` is left empty because the paper describes no positional encoding: the recurrence reads the tokens in order, and the wiki has no entry that says so.
- `activation` and `ffn-width` are left empty because the paper describes no feed-forward block: the blocks are LSTM layers. The configuration gives the character CNN's activation as `relu`, but that is one convolutional layer and not a feed-forward block of the kind the property names.
- `normalization` is left empty because the paper describes no normalization layer in the biLM; it applies layer normalization to each biLM layer before the weighted sum in some downstream models, not in the biLM itself (Section 3.2 and Appendix A.3). `vocabulary` and `context-length` are left empty because the input is purely character-based and the model reads a sequence of any length: the configuration gives a character inventory of 262 and a maximum of 50 characters per token, and no word vocabulary or context length.
- `tied-embeddings` is left empty: the only ties the paper states are of the token representation and of the softmax layer, each between the forward and backward directions (Section 3.1), which is not a tie between the input embedding and the output layer.
- `parameters`, `training-tokens`, `optimizer`, `schedule`, `batch-size` and `precision` are left empty because the paper does not state them. It reports that the biLM was trained for 10 epochs on the 1B Word Benchmark and reached an average forward and backward perplexity of 39.7 (Section 3.4), and it gives the optimizer and the batch size of the downstream task models, not of the biLM (Appendix A.3 to A.8). `license` is left empty because no source states the licence of the weights.
- `released` is left empty because no source gives a date. The paper says that the trained models and code are publicly available at `http://allennlp.org/elmo` (Section 1, footnote 1); its first arXiv version is dated 15 February 2018, and its comment on arXiv says it was first posted to OpenReview on 27 October 2017, so the entry does not choose a month between them. The developer and the affiliations are the Allen Institute for Artificial Intelligence and the Paul G. Allen School of Computer Science & Engineering of the University of Washington.
- `multi-token-prediction` is `no`: the biLM is trained to predict one token at each position, the next token in the forward direction and the previous token in the backward direction (Sections 3.1 and 3.4).
- The paper's name for a token is `t_k`, which this note writes $u_k$ because $t$ is the wiki's training time.