---
type: definition
kind: object
family: token-mixer
aliases: [Extended long short-term memory]
built-from: "[[mLSTM]]"
summary: "An LSTM family with exponential gating: the scalar-memory sLSTM with memory mixing and the matrix-memory mLSTM, stacked in residual blocks."
axis: architecture
source: "[[beck2024xlstm]]"
locator: "Section 2, Section 2.4 and Section 2.5"
mechanism: recurrent
cost-in-length: linear
state: fixed
key-value-sharing:
review: draft
---

**xLSTM** — extended long short-term memory — is the family of LSTM cells and networks that extends the LSTM with exponential gating and new memory structures, and has two members. The **sLSTM** keeps a scalar cell state and a scalar update, with an input gate that is exponential, a forget gate that is a sigmoid or an exponential, a normalizer state that sums the input gate weighted by all future forget gates, and memory mixing, the hidden-hidden recurrent connections that let the cells of a head mix. The **mLSTM** replaces the scalar state by a matrix memory that stores key-value pairs by the covariance rule, gives up memory mixing so that its recurrence can be computed in parallel over the sequence, and retrieves a value with a query. For one sLSTM cell at position $s$ of a sequence of length $T$ the cell state updates as

$$c_s = \gamma_s c_{s-1} + \iota_s z_s, \qquad \iota_s = \exp\left(\tilde\iota_s\right),$$

where $c_s$ is the scalar cell state, $z_s$ the cell input, $\gamma_s$ the forget gate, $\iota_s$ the exponential input gate and $\tilde\iota_s$ its pre-activation; the normalizer state divides the cell state before the output gate scales it. The mLSTM keeps the same gates and replaces $c_s$ by a matrix $C_s$ and the input $\iota_s z_s$ by the outer product $\iota_s v_s \kappa_s^\top$. Each cell is wrapped in a residual **xLSTM block**: the sLSTM in a block with a post up-projection, like a Transformer, and the mLSTM in a block with a pre up-projection, like a state space model, with a causal convolution, a learnable skip connection and a componentwise output gate. The blocks are stacked with pre-layer normalization into xLSTM networks, whose computation is linear and whose memory is constant in the length of the sequence.

```quote
To overcome the LSTM limitations, Extended Long Short-Term Memory (xLSTM) introduces two main modifications to the LSTM idea of Equation (1). Those modifications — exponential gating and novel memory structures — enrich the LSTM family by two members: (i) the new sLSTM (see Section 2.2) with a scalar memory, a scalar update, and memory mixing, and (ii) the new mLSTM (see Section 2.3) with a matrix memory and a covariance (outer product) update rule, which is fully parallelizable. [...] Integrating these new LSTM variants into residual block modules results in xLSTM blocks (see Section 2.4). Residually stacking those xLSTM blocks in architectures provides xLSTM architectures (see Section 2.4).
```

> [!notation]
> - $T$ — the length of the sequence.
> - $s$ — the position of a token in the sequence, from $1$ to $T$; the source writes `t`.
> - $c_s$ — the cell state of an sLSTM cell at position $s$, a scalar for one cell; the source writes `c_t`.
> - $z_s$ — the cell input of an sLSTM cell at position $s$, a scalar for one cell; the source writes `z_t`.
> - $\gamma_s$ — the forget gate at position $s$, a scalar: the decay rate of the memory; the source writes `\mathrm{f}_t`.
> - $\iota_s$ — the input gate at position $s$, a scalar: the learning rate of the memory; the source writes `\mathrm{i}_t`.
> - $\tilde\iota_s$ — the pre-activation of the input gate at position $s$, a scalar.
> - $C_s$ — the matrix memory of the mLSTM at position $s$.
> - $v_s$ — the value at position $s$, a vector.
> - $\kappa_s$ — the key at position $s$, a vector.
> - $\mathrm{sigmoid}$ — the logistic function $1/(1 + \exp(-x))$; the source writes `\sigma`.

## Remarks

- **The cells and the heads.** The sLSTM can have several memory cells, with memory mixing across the cells of a head and not across heads; the recurrent matrices are block-diagonal, one block per head, and the paper calls this parameter-efficient formulation of the cell interactions, together with the exponential gating, the new memory mixing (Section 2.2 and Appendix A.2). The mLSTM can have several heads, and because it has no memory mixing, several heads and several cells are equivalent (Section 2). Both cells can be extended to multiple memory cells, and the cell input and the gates of an sLSTM cell take the hidden state of the previous position through recurrent connections (Section 2.2). A stabilizer state keeps the exponential gates from overflowing, and the paper shows that using the stabilized gates changes neither the output of the network nor the derivatives of the loss with respect to the parameters (Section 2.2 and Appendix A.2). The cell input activation of the sLSTM is the hyperbolic tangent and its hidden state activation is the identity (Appendix A.2).
- **The blocks.** The sLSTM block passes the input through an optional causal convolution of window size four that includes a Swish activation for the input and forget gates, feeds the input for the input, forget and output gates and the cell update through a block-diagonal linear layer with four diagonal blocks, one per head, which coincide with the recurrent gate pre-activations from the previous hidden state, normalizes the hidden state head-wise with a GroupNorm, and up- and down-projects it with a gated MLP with a projection factor of $4/3$ (Appendix A.4, Figure 10). The mLSTM block up-projects the input by a factor of two, once for an external output gate and once for the cell, convolves the cell input causally with kernel size four, adds a learnable skip connection, takes the queries and keys from block-diagonal projections of block size four and the values directly, normalizes the output head-wise with a GroupNorm, adds the skip input and gates the result componentwise with the external output gate before down-projecting it (Appendix A.4, Figure 11). The blocks stand in a pre-LayerNorm residual backbone (Section 2.4).
- **Cost and state.** The paper states that, contrary to Transformers, xLSTM networks have a linear computation and a constant memory complexity with respect to the sequence length (Section 2.5). The sLSTM is not parallelizable over the sequence because of its memory mixing, while the mLSTM is parallelizable like FlashAttention or gated linear attention (Section 2.5). The paper reports that its sLSTM CUDA kernel is typically less than twice as slow as its mLSTM, and that its mLSTM kernels are not optimized and are about four times slower than FlashAttention or the scan used in Mamba (Section 2.5 and Section 5). The matrix memory needs no parameters and is updated and read with matrix operations, and the paper says the memory is compressive and suited to implementation on the edge (Section 2.5).
- **The language models.** The paper trains xLSTM language models of 125M, 350M, 760M and 1.3B parameters on 300B tokens of SlimPajama and compares them with RWKV-4, Llama and Mamba, including extrapolation from a training context of 2048 to contexts up to 16384 (Section 4.3). It states that it did not fully optimize the architecture and the hyperparameters, especially for larger models (Section 5).
- **Notation of the source.** The source writes the position as `t`, the cell state as `c_t`, the cell input as `z_t`, the input gate as `\mathrm{i}_t`, the forget gate as `\mathrm{f}_t` and the sigmoid as `\sigma`; this note writes them $s$, $c_s$, $z_s$, $\iota_s$, $\gamma_s$ and $\mathrm{sigmoid}$, because $t$ is the wiki's training time, $i$ its index, $f$ its target function and $\sigma$ its standard deviation.
- **Left empty.** `key-value-sharing` is left empty: the sLSTM has no keys and values, and although the mLSTM projects queries, keys and values for each head from block-diagonal matrices, the paper does not state how heads share them, so there is nothing for the property to record.
