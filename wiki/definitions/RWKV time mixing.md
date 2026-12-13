---
type: definition
kind: object
family: token-mixer
summary: "The channel-wise time-decayed weighted average of values that replaces attention in RWKV, computed in parallel over the positions and as a recurrent cell with a fixed-size state."
axis: architecture
source: "[[peng2023rwkv]]"
locator: "Section 3.1.2, Eq. (16); Appendix D, Eqs. (19)-(22)"
mechanism: recurrent
cost-in-length: linear
state: fixed
review: draft
---

**RWKV time mixing** is the token-mixing half of an RWKV block: in place of attention over the positions it forms, for every channel, a weighted average of the value vectors of the earlier tokens and of the current token, with a weight that decays geometrically with the distance between the positions at a rate that the layer learns, and it gates the result by the receptance. At position $t$ the layer computes

$$\omega_t = \frac{\sum_{k=1}^{t-1} \mathrm{e}^{-(t-1-k)\kappa + \zeta_k} \odot \vartheta_k + \mathrm{e}^{\gamma + \zeta_t} \odot \vartheta_t}{\sum_{k=1}^{t-1} \mathrm{e}^{-(t-1-k)\kappa + \zeta_k} + \mathrm{e}^{\gamma + \zeta_t}},$$

where $\zeta_t$ and $\vartheta_t$ are the key and the value that learned linear maps give to the token shift of the input, $\kappa$ is the learned per-channel time decay, a vector with non-negative entries, and $\gamma$ is a learned vector that weights the current token separately. The numerator and the denominator each satisfy a two-term recursion, so the layer also runs as a recurrent cell whose hidden state $(a_t, s_t)$ does not grow with the sequence:

$$a_t = \mathrm{e}^{-\kappa} \odot a_{t-1} + \mathrm{e}^{\zeta_t} \odot \vartheta_t, \qquad s_t = \mathrm{e}^{-\kappa} \odot s_{t-1} + \mathrm{e}^{\zeta_t}, \qquad \omega_t = \frac{a_{t-1} + \mathrm{e}^{\gamma + \zeta_t} \odot \vartheta_t}{s_{t-1} + \mathrm{e}^{\gamma + \zeta_t}},$$

starting from $a_0 = s_0 = 0$. The output of the block is the receptance-gated projection $\nu_t = W_{\mathrm{o}}\,(\mathrm{sigmoid}(r_t) \odot \omega_t)$.

```quote
The computation of the $WKV$ operator in our model parallels the method used in Attention Free Transformer (AFT) Zhai et al. (2021). However, unlike AFT where $W$ is a pairwise matrix, our model treats $W$ as a channel-wise vector that is modified by relative position. In our model, this recurrent behavior is defined by the time-dependent update of the $WKV$ vectors, formalized in the following equation: [...] To circumvent any potential degradation of $W$, we introduce a vector $U$ that separately attends to the current token.
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $\zeta_t$ — the key of the layer at position $t$: the vector that a learned linear projection gives to the token shift of the input; the source writes `k_t`.
> - $\vartheta_t$ — the value of the layer at position $t$, projected the same way; the source writes `v_t`.
> - $r_t$ — the receptance at position $t$: the vector that gates the output of the layer; the source writes `r_t`.
> - $\kappa$ — the time decay: a learned non-negative vector, one entry per channel, that sets the geometric rate at which the weight of an earlier token falls with the distance between positions; the source writes `w`.
> - $\gamma$ — the bonus: a learned vector that weights the current token separately from the earlier ones; the source writes `u`.
> - $a_t$ — the numerator of the weighted average at position $t$, a vector over the channels; the source writes `a_t`.
> - $s_t$ — the denominator of the weighted average at position $t$; the source writes `b_t`.
> - $\omega_t$ — the weighted average of the values at position $t$; the source writes `wkv_t`.
> - $\nu_t$ — the output of the time-mixing block at position $t$; the source writes `o_t`.
> - $W_{\mathrm{o}}$ — the learned output projection of the block; the source writes `W_o`.
> - $\mathrm{sigmoid}$ — the logistic function, applied entrywise as the gate of the block output; the source writes `\sigma`.

## Remarks

- The paper calls the block the *time-mixing* block and the weighted average its `WKV` operator (Section 3.1.2). The key, value and receptance are not projections of the raw input alone but of the token shift, a learned interpolation between the current and the previous input of the block (Section 3.1.1, Eqs. (11)-(13)).
- The source states the cost in the length of the sequence: for a batch of $B$ sequences of length $T$ and tokens of `d` channels, the matrix multiplications of one layer cost $O(BTd^2)$ and the serial scan that updates the weighted average costs $O(BTd)$ (Section 3.2). The state of one layer that the recurrent form keeps is the numerator-denominator pair, of the size of a token vector, and the full model keeps five such vectors per layer (Appendix D).
- `key-value-sharing` is left empty: the layer has no attention heads, and the paper does not state how any heads share keys and values.
- The other half of an RWKV block is the channel-mixing block, which applies the squared ReLU activation to its key and gates its output by the sigmoid of its own receptance $r'_t$ (Section 3.1.3, Eq. (18)).
