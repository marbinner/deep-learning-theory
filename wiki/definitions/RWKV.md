---
type: definition
kind: object
family: token-mixer
summary: "A token mixer that replaces attention by a channel-wise time-decayed weighted average of the values, computed in parallel like linear attention or recurrently as an RNN cell with a fixed-size state."
axis: architecture
source: "[[peng2023rwkv]]"
locator: "Section 3.1.2, Eq. (16); Appendix D, Eqs. (19)-(22)"
mechanism: recurrent
cost-in-length: linear
state: fixed
review: draft
---

A **RWKV** [[RWKV time mixing|time-mixing layer]] acts on a sequence of token vectors $\xi_1, \dots, \xi_T$ and replaces attention by a channel-wise weighted average of the values: the weight of an earlier token on the current one decays geometrically with the distance between the positions, at a rate that the layer learns for every channel, and the current token is weighted by a separate vector. At position $t$ the layer computes

$$\omega_t = \frac{\sum_{i=1}^{t-1} \mathrm{e}^{-(t-1-i)\kappa + \zeta_i} \odot \vartheta_i + \mathrm{e}^{\gamma + \zeta_t} \odot \vartheta_t}{\sum_{i=1}^{t-1} \mathrm{e}^{-(t-1-i)\kappa + \zeta_i} + \mathrm{e}^{\gamma + \zeta_t}},$$

where $\odot$ is the entrywise product, $\zeta_i$ and $\vartheta_i$ are the key and the value that a learned linear map gives to token $i$ — in the full model, of an interpolation between the current and the previous input of the block, the *token shift* — $\kappa$ is the learned per-channel time decay, a vector with non-negative entries, and $\gamma$ is a learned vector that weights the current token. The output is the receptance-gated projection $W_{\mathrm{o}}\,(\mathrm{sigmoid}(r_t) \odot \omega_t)$, with $r_t$ the receptance of the same kind as the key. Because the numerator and the denominator each satisfy a two-term recursion, the layer can be computed as an [[Recurrent network (definition)|RNN]] whose hidden state is that pair of vectors:

$$a_t = \mathrm{e}^{-\kappa} \odot a_{t-1} + \mathrm{e}^{\zeta_t} \odot \vartheta_t, \qquad s_t = \mathrm{e}^{-\kappa} \odot s_{t-1} + \mathrm{e}^{\zeta_t}, \qquad \omega_t = \frac{a_{t-1} + \mathrm{e}^{\gamma + \zeta_t} \odot \vartheta_t}{s_{t-1} + \mathrm{e}^{\gamma + \zeta_t}},$$

starting from $a_0 = s_0 = 0$. The state $(a_t, s_t)$ has the size of the token vectors and does not grow with the sequence, so generation costs constant time and memory per token, while training runs in parallel over the positions.

```quote
The computation of the $WKV$ operator in our model parallels the method used in Attention Free Transformer (AFT) Zhai et al. (2021). However, unlike AFT where $W$ is a pairwise matrix, our model treats $W$ as a channel-wise vector that is modified by relative position. [...] To circumvent any potential degradation of $W$, we introduce a vector $U$ that separately attends to the current token. [...] As stated in 3.3, the RWKV time-mixing block can be formulated as an RNN, as the $WKV$ computation can be written in such a recursive form [...] the hidden states $h$ is the numerator-denominator tuple $(a,b)$.
```

> [!notation]
> - $\xi_t$ — the input of the block at position $t$: a token vector, the token of the sequence that the layer acts on; the source writes `x_t`.
> - $\zeta_t$ — the key of the block at position $t$: a linear projection of the token shift of the input; the source writes `k_t`.
> - $\vartheta_t$ — the value of the block at position $t$, projected the same way; the source writes `v_t`.
> - $r_t$ — the receptance of the block at position $t$, projected the same way: the vector that gates the output of the block; the source writes `r_t`.
> - $\kappa$ — the time decay: a learned non-negative vector, one entry per channel, that sets the geometric rate at which the weight of an earlier token decays with the distance between positions; the source writes `w`.
> - $\gamma$ — the bonus: a learned vector that weights the current token in the WKV operator, separately from $\kappa$; the source writes `u`.
> - $a_t$ — the numerator of the WKV value at position $t$: a vector of the same dimension as the tokens, updated by the recursion above; the source writes `a_t`.
> - $s_t$ — the denominator of the WKV value at position $t$, updated by the same recursion with the values replaced by ones; the source writes `b_t`.
> - $\omega_t$ — the output of the WKV operator at position $t$: the weighted average of the values; the source writes `wkv_t`.
> - $W_{\mathrm{o}}$ — the learned output projection of the time-mixing block; the source writes `W_o`.
> - $\mathrm{sigmoid}$ — the logistic function $x \mapsto 1/(1 + \exp(-x))$, applied entrywise as the gate of the block output; the source writes `\sigma`.

## Remarks

- The source names the four interacting vectors of the block by their initials — `R` the receptance, the receiver of past information, `W` the positional weight decay vector, `K` the key and `V` the value (Section 3) — and computes the receptance, the key and the value from an interpolation of the current and the previous input of the block, the token shift (Section 3.1.1, Eqs. 11-13); `W` is a trainable parameter vector, not a projection of the token shift. The definition above is the time-mixing block alone; the channel-mixing block of the full architecture gates with the sigmoid of its own receptance $r'_t$ and applies the [[Squared ReLU]] activation, the square of the rectifier, to its key (Section 3.1.3, Eq. 18).
- In the source's derivation the interaction weight of the pair of positions $i$ and $t$ is minus the distance between the positions times `w`, a non-negative vector over the channels, so that each channel's weight decays backwards in time (Section 2.2, Eq. 10); the layer is a weighted average with a time-decaying vector in place of a softmax over all positions, and the paper presents it as a variant of linear attention (Section 1).
- The recursive form above is the algebraic one of Appendix D, Eqs. (19)-(22). The official implementation carries the recursion in a numerically safe form that also stores a shared exponent (Eqs. 23-28), and the internal state of one layer of the full model is five vectors of the model dimension — the current inputs of the two blocks and the numerator, the denominator and the exponent of the WKV value — a total of five times the model dimension times the number of layers (Appendix D).
- The cost in the length of the sequence is linear: for a batch of $B$ sequences the projections of one layer cost $O(BTd^2)$ and the WKV scan $O(BTd)$ (Section 3.2), and inference, run recurrently in time-sequential mode (Section 3.3), keeps a state of the size of the token vectors per layer (Table 1). The paper reports that RWKV follows the same log-log linear scaling law as transformers, over 45 models trained for a variety of dataset and parameter pairs (Section 4.2); the six models of Table 2 range from 169 million to 14 billion parameters (Section 4), and finetuning which doubles the context length lowers the test loss on the Pile (Section 5.2).
- The authors state one limit themselves: the funneling of information through a fixed-size vector state may limit the model on tasks that require recalling minutiae over very long contexts, unlike the full information kept by quadratic self-attention (Section 9).

## Notation of the source

- The source writes the time decay as `w`, the current-token bonus as `u`, the numerator and denominator of the WKV value as `a` and `b`, the WKV output as `wkv_t`, the key as `k` and the output projection as `W_o`; this note writes them $\kappa$, $\gamma$, $a$, $s$, $\omega_t$, $\zeta$ and $W_{\mathrm{o}}$, because `w` is the weight vector of the wiki, `u` the input weight matrix of a recurrent network, `b` a layer bias, `k` a reserved index and `W` the weight matrix of a layer. The source writes the key as `k_t` and the value as `v_t`; this note writes them $\zeta_t$ and $\vartheta_t$, because `k` is reserved. The source writes the input as `x_t` and the sigmoid as `\sigma`; this note writes them $\xi_t$ and $\mathrm{sigmoid}$, because `x` is the input of the wiki and `\sigma` its standard deviation. The receptance keeps its letter `r`.