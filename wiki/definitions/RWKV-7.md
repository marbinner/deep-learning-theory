---
type: definition
kind: object
family: token-mixer
summary: "The token mixer of RWKV-7, a recurrent layer of the RWKV line: a per-head matrix of fast weights, decayed, partly removed at the removal key and written at the replacement key by a generalized delta rule."
axis: architecture
source: "[[peng2025rwkv7]]"
locator: "Sections 3, 4.1; Eqs. (3), (12), (15)-(22), (23)-(24); Appendix C, Theorem 1"
mechanism: recurrent
cost-in-length: linear
state: fixed
key-value-sharing:
variant-of: "[[RWKV]]"
review: draft
---

A **RWKV-7** time-mixing layer acts on a sequence of token vectors $x_1, \dots, x_T$ and keeps a state $\Gamma_t$ of fast weights that a generalized delta rule updates at each position. It is a [[RWKV]] layer in which the scalar time decay and the additive recurrence of [[RWKV time mixing]] give way to a matrix-valued state and a delta-rule update: the state is a multi-headed matrix of fast weights, one matrix per head, and at position $t$ the layer first decays it, then removes from it a data-dependent fraction of the value stored at the removal key, then writes the new value at the replacement key,

$$\Gamma_t = \Gamma_{t-1}\left(\operatorname{diag}(u_t) - \hat{\kappa}_t^{\top}(a_t \odot \hat{\kappa}_t)\right) + v_t^{\top}\tilde{k}_t, \qquad \Gamma_0 = 0,$$

where $u_t \in (\exp(-\mathrm{e}^{-0.5}), 1)^{d}$ is the decay and $a_t \in (0,1)^{d}$ the in-context learning rate, both data-dependent vectors computed from the token at $t$; $\hat{\kappa}_t$ is the removal key normalized per head to unit length, $\tilde{k}_t$ the replacement key and $v_t$ the value, each a linear map of the token shift of the input; all vectors are row vectors, so $v_t^{\top}\tilde{k}_t$ is an outer product and the state is a matrix of the size of one head, $64 \times 64$ in the released models. The readout applies the receptance $r_t$ of the token to the state, normalizes it and adds the bonus,

$$q_t = \operatorname{LayerNorm}(r_t \Gamma_t^{\top}) + \xi_t, \qquad \xi_t = \left(r_t \cdot (\rho \odot \tilde{k}_t)^{\top}\right) v_t,$$

with $\rho$ a learned vector that lets the layer place extra attention on the current token, and the recombined heads are gated into the output $\zeta_t = (g_t \odot q_t) W_{\mathrm{o}}$. The update is the delta rule generalized from a scalar to a vector-valued in-context learning rate, with the removal key decoupled from the replacement key: the decay shrinks every column of the state, the middle term removes from each column the fraction $a_t$ of the value stored at the removal key, and the last term writes the value at the replacement key. The state has a fixed size, one matrix per head, so it does not grow with the sequence: the paper states constant memory usage and constant inference time per token, and the update is diagonal plus rank one, which admits efficient parallelization.

```quote
The original delta rule allowed a fixed scalar fraction of a value to be replaced from the state via its in-context learning rate parameter. [...] We parameterize $z_{t}=-\hat{\kappa}_{t}$ and $b_{t}=\hat{\kappa}_{t}\odot a_{t}$ where $a_{t}$ has elements in $(0,1)$. [...] The $\bm{wkv}$ (Weighted Key Value) is a multi-headed matrix-valued state of fast weights that undergoes dynamic evolution.
```

> [!notation]
> - $T$ — the length of the sequence, in tokens.
> - $\Gamma_t$ — the state of the layer at position $t$: the multi-headed matrix-valued state of fast weights, written `wkv` by the source, which transposes it relative to [[RWKV]] to match its code.
> - $u_t$ — the decay at position $t$: a data-dependent vector in $(\exp(-\mathrm{e}^{-0.5}), 1)^{d}$, one entry per channel, computed from the token; the source writes `w_t`.
> - $a_t$ — the in-context learning rate at position $t$: a data-dependent vector in $(0,1)^{d}$, one entry per channel, computed from the token by a sigmoid of a low-rank map; the source writes `a_t`.
> - $\hat{k}_t$ — the key precursor at position $t$: a linear map of the token shift of the input; the source writes `k_t`. The wiki reserves `k` as an index, so the precursor takes the hat accent, as other notes of the RWKV line do for symbols the wiki reserves.
> - $\kappa_t$ — the removal key at position $t$: the key precursor scaled entrywise by a learned vector; the source writes `\kappa_{t}`. The source normalizes it per head to unit length and writes the normalized key `\hat{\kappa}_{t}`; this note uses $\hat{\kappa}_t$ for the normalized key. [[RWKV]] writes $\kappa$ for its time decay, a different quantity.
> - $\hat{\kappa}_t$ — the normalized removal key at position $t$: the removal key divided by its Euclidean norm, $\hat{\kappa}_t = \kappa_t / \lVert \kappa_t \rVert_2$ (the source writes `\hat{\kappa}_{t}`).
> - $\upsilon$ — the multiplier of the delta-rule term in the generalized update rule of the source, between $0$ and $1 + \exp(-\mathrm{e}^{-0.5})$ and set to $1$ in the released language models; the source writes `c`.
> - $\tilde{k}_t$ — the replacement key at position $t$: the key precursor scaled entrywise by an interpolation between $1$ and $a_t$ with a learned weight; the source writes `\tilde{k}_{t}`.
> - $v_t$ — the value at position $t$: a linear map of the token shift of the input, interpolated with the value precursor of layer $0$ by a data-dependent gate; the source writes `v_t`.
> - $r_t$ — the receptance at position $t$: the query of the layer, a linear map of the token shift of the input; the source writes `r_t`, as in [[RWKV]].
> - $g_t$ — the gate at position $t$: a data-dependent vector in $(0,1)^{d}$ that gates the recombined heads; the source writes `g_t`.
> - $\xi_t$ — the bonus at position $t$: the extra attention on the current token, added to the normalized readout; the source writes `u_t`.
> - $q_t$ — the attention result at position $t$: the normalized readout of the state plus the bonus, per head; the source writes `p_t`.
> - $\zeta_t$ — the output of the layer at position $t$: the gated and projected attention result; the source writes `o_t`.
> - $\rho$ — the learned vector that weights the current token in the bonus; the source writes `\rho`.
> - $W_{\mathrm{o}}$ — the learned output projection of the time-mixing block; the source writes `W_o`, as in [[RWKV]].
> - $\operatorname{LayerNorm}$ — [[Layer normalization (definition)|layer normalization]], applied per head to the readout of the state.
> - $\operatorname{sigmoid}$ — the logistic function $x \mapsto 1/(1 + \exp(-x))$, applied entrywise.
> - $\mathsf{TC}$ — the class of threshold circuits, as in $\mathsf{TC}^{0}$, the constant-depth threshold circuits.

## Remarks

- The paper places the layer in a modified RWKV-6 architecture: it inherits the token shift, the bonus and the squared-rectifier feed-forward of the RWKV line, and replaces the diagonal transition of RWKV-6 with the extended delta rule (Section 2, Section 3). The generalized rule is the diagonal-plus-rank-one update $S_t = S_{t-1}(\operatorname{diag}(u_t) + \zeta_t^{\top} \beta_t) + v_t^{\top} \hat{k}_t$, of which Eq. (17) is the instance $\zeta_t = -\hat{\kappa}_t$, $\beta_t = \hat{\kappa}_t \odot a_t$ (Section 3); the paper reads the decay $u_t$ as an in-context weight decay and $a_t$ as an in-context learning rate, and the transition matrix as a scaled approximation of a Householder matrix, with all eigenvalues in $[-1, 1]$ (Section 4.1, Eq. (19)).
- The token shift is a per-channel linear interpolation between the current and the previous token, as in RWKV-4 and RWKV-5 and without the data-dependent form of RWKV-6 (Section 4.1, Eq. (3); Appendix F). The decay, the in-context learning rate, the value residual and the gate are computed from the token by low-rank maps, the decay by $u_t = \exp(-\mathrm{e}^{-0.5}\,\operatorname{sigmoid}(d_t))$ with $d_t$ a low-rank map of the token, which keeps every entry of $u_t$ above $\exp(-\mathrm{e}^{-0.5}) = 0.5452\cdots$ (Section 4.1, Eqs. (11)-(12); Appendix F).
- The value $v_t$ interpolates between the value precursor of layer $0$ and that of the current layer by a data-dependent gate, an adaptation of value residual learning (Section 4.1, Eqs. (8)-(10)). The feed-forward block is a two-layer MLP with the [[Squared ReLU]] activation at four times the model dimension, the gating matrix of the channel mixing of RWKV-4 to RWKV-6 removed (Section 4.2, Eqs. (23)-(24)).
- The state is fixed: one $64 \times 64$ matrix per head, with head size $64$ in every released model (Appendix E), and the paper states constant memory usage and constant inference time per token (Abstract). The update is diagonal plus rank one, which admits efficient parallelization (Section 3), and the parallel form of the state evolution is Eq. (18).
- The paper proves that the transition matrix of the generalized rule, $A_t = \operatorname{diag}(u_t) - \upsilon\hat{\kappa}_t^{\top}(a_t \odot \hat{\kappa}_t)$ with the multiplier $\upsilon$ of the delta-rule term, is stable when $\upsilon$ lies between $0$ and $1 + \exp(-\mathrm{e}^{-0.5})$, where $\exp(-\mathrm{e}^{-0.5})$ is the clamping lower bound of the decay, every entry of $a_t$ lies in $(0,1)$, $\hat{\kappa}_t$ is a unit row vector and the in-context learning rate is time-independent: every eigenvalue of $A$ lies in $(-1, 1)$, $A$ admits at most one negative eigenvalue, and the product of the transitions over time is bounded by a time-independent constant (Appendix C, Theorem 1). The paper sets the multiplier to $1$ in the released language models (Appendix C). Under standard complexity conjectures the architecture can perform state tracking and recognize all regular languages, exceeding the class $\mathsf{TC}^{0}$ of threshold circuits that transformers are conjectured to be limited to (Abstract; Section 2), and the authors note that the pretrained models allow only part of the range of possible negative eigenvalues because of training instabilities (Section 2, footnote 4).
- The properties of the family that the source does not state are left empty. The source splits the layer's quantities into heads of equal width, one sixty-fourth of the model width in the released models, and runs every operation per head (Section 4.1, Appendix E), but it says nothing about how the heads share keys and values, so `key-value-sharing` is left empty: `none` would assert that the source says there is no sharing, which it does not. The paper gives no positional encoding of its own: its vector-valued decay plays the part a positional encoding plays in other models (Appendix F).