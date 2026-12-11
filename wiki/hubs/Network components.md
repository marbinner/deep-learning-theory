---
type: hub
summary: "The parts that networks are built from: activation functions, normalizations, initializations, positional encodings, token mixers, residual connections, expert routing and regularizers, each with its defining properties."
symbol: '\sigma(Wx + b)'
---

Each entry below is a catalogue entry: one design choice, with the properties that its definition fixes, the paper that introduced it, the choices it varies, and the statements of the wiki about it. The [[catalogue]] shows each family as a table.

## Activation functions

- [[ReLU]] (activation) — the rectified linear unit, the positive part of its input.
- [[Leaky ReLU]] (activation) — a rectifier with a small fixed slope for negative inputs.
- [[PReLU]] (activation) — a rectifier whose negative slope is learned.
- [[ELU]] (activation) — the exponential linear unit, smooth with negative values that saturate.
- [[SELU]] (activation) — the scaled exponential linear unit of self-normalizing networks.
- [[GELU]] (activation) — the Gaussian error linear unit, its input weighted by the Gaussian distribution function.
- [[SiLU]] (activation) — the sigmoid-weighted linear unit, also called Swish.
- [[Mish]] (activation) — a smooth, non-monotone activation, its input times the hyperbolic tangent of the softplus.
- [[Softplus]] (activation) — the smooth approximation of the rectifier, the logarithm of one plus the exponential.
- [[Logistic sigmoid]] (activation) — the logistic function as an activation.
- [[Hyperbolic tangent]] (activation) — the hyperbolic tangent as an activation.
- [[Squared ReLU]] (activation) — the square of the rectifier, used in the feed-forward layers of Primer.
- [[Maxout]] (activation) — the maximum over several linear functions of the input.
- [[GLU]] (activation) — the gated linear unit: one projection times the sigmoid of another.
- [[SwiGLU]] (activation) — the gated linear unit with the SiLU as its gate, the feed-forward layer of most recent language models.
- [[GeGLU]] (activation) — the gated linear unit with the GELU as its gate.
- [[ReGLU]] (activation) — the gated linear unit with the rectifier as its gate.

## Normalization

- [[Batch normalization]] (normalization) — normalizes each feature by the statistics of the minibatch.
- [[Layer normalization (definition)]] (normalization) — normalizes each example over its features.
- [[RMSNorm]] (normalization) — layer normalization by the root mean square alone, without centring.
- [[Group normalization]] (normalization) — normalizes over groups of channels within each example.
- [[Instance normalization]] (normalization) — normalizes each channel of each example over its spatial positions.
- [[Weight normalization]] (normalization) — reparametrizes each weight vector by its direction and its norm.
- [[Spectral normalization]] (normalization) — divides a weight matrix by its largest singular value.
- [[QK-norm]] (normalization) — normalizes queries and keys before their dot product in attention.
- [[Dynamic Tanh]] (normalization) — replaces normalization layers in transformers by an elementwise scaled hyperbolic tangent.
- [[Local response normalization]] (normalization) — the normalization across neighbouring channels of AlexNet.

## Initialization

- [[LeCun initialization]] (initialization) — weights with variance one over the fan-in.
- [[Glorot initialization]] (initialization) — weights with variance two over the sum of fan-in and fan-out, also called Xavier initialization.
- [[He initialization]] (initialization) — weights with variance two over the fan-in, for rectifier networks, also called Kaiming initialization.
- [[Orthogonal initialization]] — weight matrices drawn uniformly from the orthogonal matrices.
- [[Fixup]] (initialization) — an initialization that trains deep residual networks without normalization.
- [[SkipInit]] (initialization) — residual branches multiplied by a learned scalar that starts at zero.

## Positional encodings

- [[Sinusoidal positional encoding]] — fixed sines and cosines of the position added to the input, as in the original transformer.
- [[Learned absolute position embeddings]] (positional-encoding) — a learned vector for each position added to the input.
- [[Relative position representations]] (positional-encoding) — learned embeddings of the distance between positions inside attention.
- [[T5 relative position bias]] (positional-encoding) — a learned bias on the attention logits for each bucket of relative distance.
- [[ALiBi]] (positional-encoding) — attention with linear biases: a penalty on the logits proportional to the distance.
- [[RoPE]] (positional-encoding) — rotary position embedding: queries and keys rotated by angles proportional to their position.
- [[xPos]] (positional-encoding) — rotary embedding with an exponential decay for extrapolation to longer sequences.
- [[NoPE]] (positional-encoding) — no positional encoding in a causal transformer, which can still infer positions.
- [[Position interpolation]] (positional-encoding) — extends the context of a rotary model by scaling positions down into the trained range.
- [[YaRN]] (positional-encoding) — extends the context of a rotary model by scaling its frequencies unevenly.

## Token mixers

- [[Multi-head attention]] — scaled dot-product softmax attention with several heads in parallel.
- [[Multi-query attention]] (token-mixer) — attention in which all query heads share one key and one value head.
- [[Grouped-query attention]] (token-mixer) — attention in which groups of query heads share key and value heads.
- [[Multi-head latent attention]] (token-mixer) — attention whose keys and values are compressed into a low-rank latent vector, of DeepSeek-V2.
- [[Sliding-window attention]] (token-mixer) — attention restricted to a window of recent positions.
- [[Sparse Transformer attention]] (token-mixer) — factorized sparse attention patterns of the Sparse Transformer.
- [[Native sparse attention]] (token-mixer) — hardware-aligned sparse attention that is trained end to end, of DeepSeek.
- [[DeepSeek Sparse Attention]] (token-mixer) — the fine-grained sparse attention with a lightning indexer of DeepSeek-V3.2.
- [[Differential attention]] (token-mixer) — the difference of two softmax attention maps, of the Differential Transformer.
- [[Linear attention model (definition)|Linear attention]] — attention with the softmax replaced by a kernel feature map, computed as a recurrence.
- [[Performer attention]] (token-mixer) — linear attention by random features that approximate the softmax kernel.
- [[Gated linear attention]] (token-mixer) — linear attention with a data-dependent gate on its state.
- [[Lightning attention]] (token-mixer) — the linear attention of MiniMax-01.
- [[RetNet retention]] (token-mixer) — the retention mechanism of RetNet, with parallel, recurrent and chunked forms.
- [[RWKV]] (token-mixer) — a recurrent network with linear attention-like time mixing.
- [[S4]] (token-mixer) — the structured state-space sequence model.
- [[Hyena]] (token-mixer) — long convolutions with data-controlled gating in place of attention.
- [[Mamba]] (token-mixer) — a selective state-space model whose parameters depend on the input.
- [[Mamba-2]] (token-mixer) — the state-space model of the state-space duality, with scalar decay.
- [[DeltaNet]] (token-mixer) — linear attention whose state is updated by the delta rule.
- [[Gated DeltaNet]] (token-mixer) — the delta rule combined with a gate that decays the state.
- [[Kimi Delta Attention]] (token-mixer) — the gated delta rule with channel-wise gates of Kimi Linear.

## Residual connections

- [[Residual connection]] — the identity added to the output of a block.
- [[Highway connection]] (connection) — a gated mixture of the identity and the output of a layer.
- [[Dense connectivity]] (connection) — each layer receives the outputs of all earlier layers, as in DenseNet.
- [[ReZero]] (connection) — a residual branch multiplied by a learned scalar initialized at zero, with no normalization.
- [[LayerScale]] (connection) — a learned diagonal scaling of each residual branch, initialized small.
- [[Hyper-connections]] (connection) — several residual streams mixed by learned connections in place of one residual connection.
- [[Manifold-constrained hyper-connections]] (connection) — hyper-connections whose mixing matrices are projected onto the doubly stochastic matrices, of DeepSeek.
- [[Attention residuals]] (connection) — each layer combines the outputs of earlier layers by attention over depth in place of a fixed sum.

## Mixture-of-experts routing

- [[Sparsely-gated mixture of experts]] (routing) — top-k gating over many feed-forward experts with a noisy router and a balancing loss.
- [[Switch routing]] (routing) — each token is sent to the single expert with the highest router score.
- [[Expert choice routing]] (routing) — each expert chooses its tokens, so that the load is balanced by construction.
- [[Hash routing]] (routing) — tokens assigned to experts by a fixed hash.
- [[BASE layers]] (routing) — routing as a balanced assignment problem.
- [[Soft mixture of experts]] (routing) — each expert processes weighted averages of all tokens.
- [[DeepSeekMoE]] (routing) — fine-grained experts with shared experts that every token uses.
- [[Auxiliary-loss-free load balancing]] (routing) — a bias on the router scores adjusted to balance the load, of DeepSeek-V3.

## Regularizers

- [[Dropout (definition)]] (regularizer) — sets each unit to zero at random during training.
- [[DropConnect]] (regularizer) — sets each weight to zero at random during training.
- [[Stochastic depth]] (regularizer) — skips each residual block at random during training.
- [[Weight decay (definition)]] (regularizer) — shrinks the weights towards zero at each step.
- [[Label smoothing]] (regularizer) — trains against a mixture of the one-hot label and the uniform distribution.
- [[Mixup]] (regularizer) — trains on convex combinations of pairs of examples and of their labels.
- [[CutMix]] (regularizer) — pastes a patch of one image into another and mixes the labels by area.
- [[Cutout]] (regularizer) — masks out a random square of each input image.
- [[Z-loss]] (regularizer) — a penalty on the squared logarithm of the softmax normalizer.
