---
type: definition
kind: object
family: token-mixer
summary: "The matrix-memory LSTM cell of xLSTM, whose cell state is a matrix updated by a covariance rule and read out through a query."
axis: architecture
source: "[[beck2024xlstm]]"
locator: "Section 2.3, Eqs. (18)-(27), and Appendix A.3"
mechanism: recurrent
cost-in-length: linear
state: fixed
review: draft
---

**mLSTM** is the matrix-memory cell of [[xLSTM]]: instead of the scalar cell state of an LSTM it keeps a matrix $C_s \in \mathbb{R}^{d \times d}$, stores a key-value pair in it by the covariance rule, decays the memory with a forget gate, scales the new pair with an input gate, and retrieves a value with a query. At position $s$ of a sequence of length $T$ the cell updates

$$C_s = \gamma_s C_{s-1} + \iota_s v_s \kappa_s^\top, \qquad r_s = \gamma_s r_{s-1} + \iota_s \kappa_s,$$

and returns

$$h_s = \omega_s \odot \frac{C_s q_s}{\max\left(\left|r_s^\top q_s\right|, 1\right)},$$

where $r_s \in \mathbb{R}^d$ is the normalizer state and the query, key and value are projections of the input $x_s$,

$$q_s = P_{\mathrm{q}} x_s + c_{\mathrm{q}}, \qquad \kappa_s = \frac{1}{\sqrt{d}} P_{\mathrm{k}} x_s + c_{\mathrm{k}}, \qquad v_s = P_{\mathrm{v}} x_s + c_{\mathrm{v}}.$$

The gates are

$$\iota_s = \exp\left(\tilde\iota_s\right), \qquad \gamma_s = \mathrm{sigmoid}\left(\tilde\gamma_s\right) \ \text{or} \ \exp\left(\tilde\gamma_s\right), \qquad \omega_s = \mathrm{sigmoid}\left(\tilde\omega_s\right),$$

with $\tilde\iota_s = u_{\mathrm{i}}^\top x_s + c_{\mathrm{i}}$, $\tilde\gamma_s = u_{\mathrm{f}}^\top x_s + c_{\mathrm{f}}$ and $\tilde\omega_s = P_{\mathrm{o}} x_s + c_{\mathrm{o}}$. The forget gate is the decay rate of the memory and the input gate its learning rate; the output gate scales the retrieved vector. A layer may have several heads, and because the cell has no memory mixing between units, several heads and several cells are equivalent. The recurrence can be computed in parallel over a sequence for training and run recurrently with a fixed-size state for generation.

```quote
To enhance storage capacities of LSTMs,
we increase the LSTM memory cell from a scalar $c\in\mathbb{R}$
to a matrix $\bm{C}\in\mathbb{R}^{d\times d}$.
Hence, retrieval is performed via a matrix multiplication.
At time $t$, we want to store a pair of vectors,
the key $\bm{k}_{t}\in\mathbb{R}^{d}$ and the value $\bm{v}_{t}\in\mathbb{R}^{d}$
(we use the Transformer terminology).
Later at time $t+\tau$, the value $\bm{v}_{t}$ should be retrieved
by a query vector $\bm{q}_{t+\tau}\in\mathbb{R}^{d}$.
[...]
The covariance update rule (Sejnowski, 1977; Dayan & Willshaw, 1991)
for storing a key-value pair is

$\displaystyle\bm{C}_{t}\ $
$\displaystyle=\ \bm{C}_{t-1}\ +\ \bm{v}_{t}\ \bm{k}_{t}^{\top}\ .$

(18)

[...]
In this spirit,
we integrate the covariance update rule into the LSTM framework, where
the forget gate corresponds to decay rate and the input gate to the learning rate,
while the output gate scales the retrieved vector.
```

> [!notation]
> - $T$ — the length of the sequence.
> - $s$ — the position of a token in the sequence, from $1$ to $T$; the source writes `t`.
> - $C_s$ — the matrix memory at position $s$, a matrix in $\mathbb{R}^{d \times d}$.
> - $r_s$ — the normalizer state at position $s$: a vector in $\mathbb{R}^d$ that sums the keys weighted by the input gate and all future forget gates.
> - $q_s$ — the query at position $s$, a vector in $\mathbb{R}^d$.
> - $\kappa_s$ — the key at position $s$, a vector in $\mathbb{R}^d$.
> - $v_s$ — the value at position $s$, a vector in $\mathbb{R}^d$.
> - $h_s$ — the hidden state at position $s$, a vector in $\mathbb{R}^d$.
> - $\gamma_s$ — the forget gate at position $s$, a scalar: the decay rate of the memory.
> - $\iota_s$ — the input gate at position $s$, a scalar: the learning rate of the memory.
> - $\omega_s$ — the output gate at position $s$, a vector in $\mathbb{R}^d$ that scales the retrieved vector entrywise.
> - $\tilde\gamma_s$ — the pre-activation of the forget gate at position $s$, a scalar.
> - $\tilde\iota_s$ — the pre-activation of the input gate at position $s$, a scalar.
> - $\tilde\omega_s$ — the pre-activation of the output gate at position $s$, a vector in $\mathbb{R}^d$.
> - $P_{\mathrm{q}}$, $P_{\mathrm{k}}$, $P_{\mathrm{v}}$ — the learned projection matrices that give the query, key and value, each in $\mathbb{R}^{d \times d}$.
> - $P_{\mathrm{o}}$ — the learned projection matrix that gives the output gate, in $\mathbb{R}^{d \times d}$.
> - $c_{\mathrm{q}}$, $c_{\mathrm{k}}$, $c_{\mathrm{v}}$, $c_{\mathrm{o}}$ — the learned bias vectors of those projections, each in $\mathbb{R}^d$.
> - $u_{\mathrm{i}}$, $u_{\mathrm{f}}$ — the learned weight vectors of the scalar input and forget gates, each in $\mathbb{R}^d$.
> - $c_{\mathrm{i}}$, $c_{\mathrm{f}}$ — the learned biases of the scalar input and forget gates.
> - $\mathrm{sigmoid}$ — the logistic function $1/(1 + \exp(-x))$; the source writes `\sigma`.

## Remarks

- **The covariance rule.** The source calls the update $C_s = C_{s-1} + v_s \kappa_s^\top$ the covariance update rule and cites it to Sejnowski (1977) and Dayan & Willshaw (1991). It assumes a layer norm before projecting the inputs to keys and values, so they have zero mean, and separately says that the rule is optimal for a maximal separability of retrieved binary vectors, equivalent to a maximal signal/noise ratio. The paper says the covariance update rule is equivalent to Fast Weight Programmers, which were later equipped with a constant decay rate multiplied to the previous memory and a constant learning rate multiplied to the new outer product; it integrates the rule into the LSTM framework, where the forget gate corresponds to the decay rate and the input gate to the learning rate, while the output gate scales the retrieved vector (Section 2.3).
- **The normalizer and the lower bound.** The normalizer state $r_s$ records the strength of the gates: it sums the keys, each weighted by the input gate and all future forget gates (Section 2.3). The dot product $r_s^\top q_s$ can be close to zero, so the denominator is the absolute value of this dot product, lower bounded by a threshold that the paper takes as $1.0$ (Section 2.3).
- **Exponential gates.** The input gate is exponential in the paper's main equations, and the forget gate is either the sigmoid or the exponential of its pre-activation (Section 2.3, Eqs. (25)-(27)). The paper's ablation of gating techniques considers an xLSTM with a sigmoid forget gate and an exponential input gate (Section 4.2, Table 2); it says that exponential gates let the cell revise storage decisions and that input-dependent gates improve performance.
- **Notation of the source.** The source writes the position as `t`, the matrix memory as `\bm{C}_t`, the normalizer state as `\bm{n}_t`, the scalar gates as `\mathrm{i}_t` and `\mathrm{f}_t`, the output gate as `\mathbf{o}_t`, the key as `\bm{k}_t`, and the sigmoid as `\sigma`; this note writes them $s$, $C_s$, $r_s$, $\iota_s$, $\gamma_s$, $\omega_s$, $\kappa_s$ and $\mathrm{sigmoid}$, because $t$ is the wiki's training time, $n$ its sample size, $\sigma$ its standard deviation, and $i$, $k$ and $o$ are the wiki's indices and order. The source's `\bm{W}_q`, `\bm{W}_k`, `\bm{W}_v` and `\bm{W}_o` are this note's $P_{\mathrm{q}}$, $P_{\mathrm{k}}$, $P_{\mathrm{v}}$ and $P_{\mathrm{o}}$, its `\bm{b}_q`, `\bm{b}_k`, `\bm{b}_v` and `\bm{b}_o` are $c_{\mathrm{q}}$, $c_{\mathrm{k}}$, $c_{\mathrm{v}}$ and $c_{\mathrm{o}}$, and its `\bm{w}_{\mathrm{i}}`, `\bm{w}_{\mathrm{f}}`, `b_{\mathrm{i}}` and `b_{\mathrm{f}}` are $u_{\mathrm{i}}$, $u_{\mathrm{f}}$, $c_{\mathrm{i}}$ and $c_{\mathrm{f}}$.
- **The cell and the block.** The paper calls mLSTM a memory cell and wraps it in an xLSTM block with a pre-up-projection residual structure, a causal convolution, a learnable skip connection and a component-wise output gate (Section 2.4 and Appendix A.4, Figure 11). This note defines the cell alone, which is the token mixer; the block is part of the [[xLSTM]] entry.
- **Where the numbers of the head come from.** The paper says that multiple heads and multiple cells are equivalent for mLSTM because there is no memory mixing, so the cell above is written for one head and $d$ is the dimension of the head (Section 2.3). The paper's language models use the cell as one component of a residual stack, not as a standalone model.
- **Left empty.** The entry leaves `key-value-sharing` empty: the paper's caption gives the queries and keys as block-diagonal projection matrices of block size 4 and says the values are fed directly, skipping the convolution, but it does not state how the values are shared across heads (Appendix A.4, Figure 11).
