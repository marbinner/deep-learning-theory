---
type: hub
aliases: [Network components of deep learning]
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
- [[ReLU6]] (activation) — the rectifier capped at six, used in MobileNet.
- [[Hard swish]] (activation) — a piecewise-linear approximation of the SiLU, from MobileNetV3.
- [[Hard sigmoid]] (activation) — a piecewise-linear approximation of the logistic sigmoid.
- [[Softsign]] (activation) — the input over one plus its absolute value.
- [[CELU]] (activation) — the continuously differentiable exponential linear unit.
- [[Sine activation]] (activation) — the sine as an activation, as in the implicit neural representations of SIREN.
- [[Snake activation]] (activation) — the input plus the squared sine of a multiple of it, for periodic functions.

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
- [[DeepNorm]] (normalization) — a rescaled residual with post-normalization that trains transformers with a thousand layers.
- [[Sandwich normalization]] (normalization) — a normalization both before and after each sublayer of the residual branch.
- [[Batch renormalization]] (normalization) — batch normalization corrected towards the moving statistics, for small or non-i.i.d. batches.
- [[Normalized Transformer]] (normalization) — the nGPT design, in which every vector of the residual stream and the weights lie on the unit sphere.
- [[Weight standardization]] (normalization) — standardizes each convolutional filter to zero mean and unit variance.
- [[Peri-LN]] (normalization) — normalization of both the input and the output of each sublayer.
- [[QK normalization]] (normalization) — normalizing queries and keys before attention, against growing attention logits.
- [[Peri-layer normalization]] (normalization) — normalization around each sublayer, both of its input and of its output.

## Initialization

- [[LeCun initialization]] (initialization) — weights with variance one over the fan-in.
- [[Glorot initialization]] (initialization) — weights with variance two over the sum of fan-in and fan-out, also called Xavier initialization.
- [[He initialization]] (initialization) — weights with variance two over the fan-in, for rectifier networks, also called Kaiming initialization.
- [[Orthogonal initialization]] — weight matrices drawn uniformly from the orthogonal matrices.
- [[Fixup]] (initialization) — an initialization that trains deep residual networks without normalization.
- [[SkipInit]] (initialization) — residual branches multiplied by a learned scalar that starts at zero.
- [[Delta-orthogonal initialization]] (initialization) — convolution kernels orthogonal at the centre and zero elsewhere, which trains convolutional networks of ten thousand layers.
- [[T-Fixup]] (initialization) — an initialization that trains transformers without warmup or layer normalization.
- [[LSUV initialization]] (initialization) — layer-sequential unit-variance initialization: orthogonal weights rescaled layer by layer on a batch of data.
- [[Identity initialization]] (initialization) — recurrent weights started at the identity, as in the IRNN.
- [[Mimetic initialization]] (initialization) — initializing attention weights to mimic the structure of trained ones.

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
- [[LongRoPE]] (positional-encoding) — a search over non-uniform rescalings of rotary embeddings that extends the context to two million tokens.
- [[FIRE positional encoding]] (positional-encoding) — functional interpolation of relative positions by a learned function of the normalized distance.
- [[Contextual position encoding]] (positional-encoding) — CoPE: positions counted by gates that depend on the context.
- [[Kerple]] (positional-encoding) — a kernelized relative positional embedding for length extrapolation.
- [[NTK-aware scaling]] (positional-encoding) — rescaling the base of rotary embeddings to extend the context.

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
- [[Linformer attention]] (token-mixer) — attention whose keys and values are projected to a fixed length, linear in the sequence length.
- [[Reformer attention]] (token-mixer) — attention restricted to buckets of locality-sensitive hashing.
- [[Longformer attention]] (token-mixer) — sliding-window attention with a few tokens that attend globally.
- [[BigBird attention]] (token-mixer) — sparse attention that combines windowed, global and random attention.
- [[FNet Fourier mixing]] (token-mixer) — the attention layer replaced by a Fourier transform.
- [[MLP-Mixer token mixing]] (token-mixer) — a multilayer perceptron applied across the tokens of each channel.
- [[H3]] (token-mixer) — the Hungry Hungry Hippos layer: two state space models with multiplicative interactions.
- [[Monarch Mixer]] (token-mixer) — mixing along the sequence and the channels with structured Monarch matrices.
- [[xLSTM]] (token-mixer) — the extended long short-term memory with exponential gating and a matrix memory.
- [[Griffin recurrence]] (token-mixer) — the real-gated linear recurrent unit of Griffin and Hawk.
- [[RWKV-7]] (token-mixer) — the Goose architecture of RWKV with a generalized delta rule.
- [[Test-time training layer]] (token-mixer) — a layer whose hidden state is a model trained by a step of self-supervised learning on each token.
- [[Titans memory]] (token-mixer) — a neural long-term memory updated at test time by the gradient of a surprise loss.
- [[Mixture of block attention]] (token-mixer) — MoBA: each query attends to the blocks of keys chosen by a gate.
- [[Gated attention]] (token-mixer) — the output of softmax attention multiplied by a sigmoid gate of the input, as in Qwen3-Next.
- [[Sigmoid attention]] (token-mixer) — attention whose weights are sigmoids of the logits instead of a softmax.
- [[Forgetting Transformer]] (token-mixer) — softmax attention with a forget gate that down-weights the logits of earlier tokens.
- [[LSH attention]] (token-mixer) — the locality-sensitive hashing attention of the Reformer.
- [[FlashAttention]] (token-mixer) — exact attention computed in tiles to reduce memory traffic.
- [[Selective state space model]] (token-mixer) — the input-dependent state space layer of Mamba.
- [[RWKV time mixing]] (token-mixer) — the recurrent token mixing of RWKV.
- [[mLSTM]] (token-mixer) — the matrix-memory LSTM cell of xLSTM.
- [[Stick-breaking attention]] (token-mixer) — attention weights from a stick-breaking process instead of a softmax.

## Residual connections

- [[Residual connection]] — the identity added to the output of a block.
- [[Highway connection]] (connection) — a gated mixture of the identity and the output of a layer.
- [[Dense connectivity]] (connection) — each layer receives the outputs of all earlier layers, as in DenseNet.
- [[ReZero]] (connection) — a residual branch multiplied by a learned scalar initialized at zero, with no normalization.
- [[LayerScale]] (connection) — a learned diagonal scaling of each residual branch, initialized small.
- [[Hyper-connections]] (connection) — several residual streams mixed by learned connections in place of one residual connection.
- [[Manifold-constrained hyper-connections]] (connection) — hyper-connections whose mixing matrices are projected onto the doubly stochastic matrices, of DeepSeek.
- [[Attention residuals]] (connection) — each layer combines the outputs of earlier layers by attention over depth in place of a fixed sum.
- [[Parallel attention and feed-forward]] (connection) — the attention and feed-forward sublayers applied to the same input and summed, as in GPT-J and PaLM.
- [[Value residual learning]] (connection) — the values of the first layer added to those of every later layer.
- [[DenseFormer]] (connection) — each block's input a learned weighted average of the outputs of all earlier blocks.
- [[U-Net skip connection]] (connection) — the features of the encoder concatenated with those of the decoder at the same resolution.

## Mixture-of-experts routing

- [[Sparsely-gated mixture of experts]] (routing) — top-k gating over many feed-forward experts with a noisy router and a balancing loss.
- [[Switch routing]] (routing) — each token is sent to the single expert with the highest router score.
- [[Expert choice routing]] (routing) — each expert chooses its tokens, so that the load is balanced by construction.
- [[Hash routing]] (routing) — tokens assigned to experts by a fixed hash.
- [[BASE layers]] (routing) — routing as a balanced assignment problem.
- [[Soft mixture of experts]] (routing) — each expert processes weighted averages of all tokens.
- [[DeepSeekMoE]] (routing) — fine-grained experts with shared experts that every token uses.
- [[Auxiliary-loss-free load balancing]] (routing) — a bias on the router scores adjusted to balance the load, of DeepSeek-V3.
- [[Mixture of depths]] (routing) — a router that lets each token skip a block, so that compute varies across tokens.
- [[ReLU routing]] (routing) — ReMoE: experts gated by a rectifier with an adaptive sparsity penalty instead of top-k.
- [[Top-k softmax routing]] (routing) — each token sent to the k experts with the largest router probabilities, the routing of most mixture-of-experts language models.
- [[Top-k gating]] (routing) — each token is sent to the k experts with the largest router scores.
- [[Soft MoE]] (routing) — experts that process weighted mixtures of all tokens.
- [[Shared experts]] (routing) — experts that every token uses in addition to the routed ones.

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
- [[DropBlock]] (regularizer) — dropout of contiguous regions of a feature map.
- [[Random erasing]] (regularizer) — a random rectangle of each training image replaced by noise.
- [[Shake-Shake regularization]] (regularizer) — the branches of a residual block mixed with random weights in the forward and backward passes.
- [[AutoAugment]] (regularizer) — a data augmentation policy found by search.
- [[RandAugment]] (regularizer) — data augmentation by a fixed number of random transformations of a single magnitude.
- [[Gradient penalty]] (regularizer) — a penalty on the norm of the gradient of the output with respect to the input.
- [[R-Drop]] (regularizer) — a consistency penalty between two dropout passes of the same input.
- [[Manifold mixup]] (regularizer) — mixup of hidden representations.
- [[Max-norm constraint]] (regularizer) — bounding the norm of each unit's incoming weights.
- [[Jacobian regularization]] (regularizer) — penalizing the norm of the input-output Jacobian.
