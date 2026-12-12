---
type: definition
kind: object
family: token-mixer
aliases: [RG-LRU, real-gated linear recurrent unit]
summary: "The token mixer of Griffin and Hawk: a gated linear recurrence with a learned real diagonal weight, a recurrence gate raised to a power and an input gate, keeping a state of fixed size."
axis: architecture
source: "[[de2024griffin]]"
locator: "Section 2.4, Equations (1) to (4)"
mechanism: recurrent
cost-in-length: linear
state: fixed
key-value-sharing:
review: draft
---

The **Griffin recurrence** — the real-gated linear recurrent unit (RG-LRU) of Griffin and Hawk — is a recurrent token mixer that mixes the positions of a sequence through one state vector: it compresses the whole sequence into a single vector that is updated once per position, so at generation time nothing of the past is kept beyond that vector and no cache grows with the sequence. On a sequence of inputs $\xi_1, \dots, \xi_T$, with $\xi_t \in \mathbb{R}^m$, the layer keeps a state $h_t \in \mathbb{R}^m$ of the same width as the input, the hidden state of the kind a recurrent network keeps — and, at each position $t$, computes the two gates

$$r_t = \mathrm{sigmoid}(\hat{W}_{\mathrm{a}}\, \xi_t + \hat{b}_{\mathrm{a}}), \qquad u_t = \mathrm{sigmoid}(\hat{W}_{\mathrm{x}}\, \xi_t + \hat{b}_{\mathrm{x}}),$$

and then the state update

$$a_t = a^{\,c\, r_t}, \qquad h_t = a_t \odot h_{t-1} + \sqrt{1 - a_t^2} \odot (u_t \odot \xi_t),$$

with output $v_t = h_t$. Here $\odot$ is the entrywise product, $r_t$ is the **recurrence gate** and $u_t$ the **input gate**, each the [[Logistic sigmoid]] of an affine function of the input, and $a \in [0,1]^m$ is the learned diagonal recurrent weight, parameterized as $a = \mathrm{sigmoid}(\Lambda)$ for a learnable $\Lambda$, so every entry stays in $[0,1]$ and the recurrence is stable; $c = 8$ is a fixed constant. The gate $r_t$ raises $a$ to the entrywise power $c\, r_t$: with $r_t$ near $0$ the power is near $0$, $a_t$ is near $1$ and the previous state is kept, and with $r_t$ near $1$ the power is near $c$, $a_t$ is near $a^{c}$ and the previous state is decayed by $a_t$. The paper stresses that this gate is biased towards retaining information: unlike the usual gates, which interpolate fully between the hidden state and the new observation, it does not allow fully discarding the contribution of $h_{t-1}$, which depends on the value of $\Lambda$ (Section 2.4, "Gate behaviour", and Appendix A). The gate $u_t$ scales the new input down before it enters, as in an LSTM. The coefficient $a_t$ of the previous state and $\sqrt{1 - a_t^2}$ of the gated input always satisfy $a_t^2 + (1 - a_t^2) = 1$ entrywise. All operations are elementwise, neither gate depends on $h_{t-1}$, and with the gates fixed the update is a diagonal linear recurrence computable as a scan over the positions: the cost grows linearly in the length of the sequence and the state has the size of the token vectors, independent of $T$.

```quote
Our proposed RG-LRU layer has a simple recurrence inspired by the Linear Recurrent Unit (LRU) (Orvieto et al., 2023b), but incorporates a gating mechanism motivated by the literature on non-linear RNNs, in particular LSTMs (Hochreiter and Schmidhuber, 1997) and GRUs (Chung et al., 2014). [...] The output of the layer is $y_{t}=h_{t}$, and the non-linearity $\sigma$ in the equations is the $\sigmoid$ function. The recurrent weight $a$ in Equation (4) is diagonal. Hence all operations are element-wise. We parameterize $a$ in Equation (3) as $a=\sigma(\Lambda)$, where $\Lambda$ is a learnable parameter. This guarantees that $0\leq a\leq 1$, ensuring that the recurrence is stable. The variable $c$ is a scalar-valued constant set to $8$. [...] The layer has gates on both the input $x$ and the recurrent weight $a$. However, neither gate depends on the recurrent state $h_{t-1}$, which ensures that the computation can be executed efficiently on device.
```

> [!notation]
> - $T$ — the length of the input sequence: its number of tokens.
> - $\xi_t$ — the input of the layer at position $t$, a vector in $\mathbb{R}^m$; the source writes `x_t`.
> - $h_t$ — the state of the layer at position $t$, a vector in $\mathbb{R}^m$; the source writes `h_t`.
> - $v_t$ — the output of the layer at position $t$, equal to the state $h_t$; the source writes `y_t`.
> - $r_t$ — the recurrence gate at position $t$: the sigmoid of an affine function of $\xi_t$, a vector in $(0,1)^m$; the source writes `r_t`.
> - $u_t$ — the input gate at position $t$: the sigmoid of an affine function of $\xi_t$, a vector in $(0,1)^m$; the source writes `i_t`.
> - $a_t$ — the effective recurrence coefficient at position $t$: the learned diagonal recurrent weight $a$ raised to the entrywise power $c\, r_t$, a vector in $(0,1)^m$; the source writes `a_t`.
> - $\Lambda$ — the learnable parameter whose sigmoid is the recurrent weight $a$; the source writes `\Lambda`.
> - $c$ — the fixed scalar constant of the exponent of the recurrence weight, set to $8$; the source writes `c`.
> - $\mathrm{softplus}$ — the function $x \mapsto \log(1 + \exp(x))$, applied entrywise; the source writes `\softplus`.
> - $D$ — the model width: the dimension of the residual stream and of the tokens of the sequence; the source writes `D`.
> - $\hat{W}_{\mathrm{a}}$, $\hat{b}_{\mathrm{a}}$ — the weight matrix and the bias vector of the affine function inside the recurrence gate; the source writes `W_a` and `b_a`.
> - $\hat{W}_{\mathrm{x}}$, $\hat{b}_{\mathrm{x}}$ — the weight matrix and the bias vector of the affine function inside the input gate; the source writes `W_x` and `b_x`.
> - $\mathrm{sigmoid}$ — the [[Logistic sigmoid|logistic sigmoid]], applied entrywise; the source writes `\sigma`.

## Remarks

- **The layer is a recurrent network.** The layer keeps one state vector that it updates at every position with the same map, as a [[Recurrent network (definition)|recurrent network]] does; the state has the width $m$ of the token vectors and is the only thing carried from one position to the next.
- **The block around the layer.** The layer alone is the token mixer. In the Griffin architecture it sits inside a recurrent block (Section 2.3): a small separable Conv1D of temporal filter width 4 followed by the RG-LRU on one branch, the [[GeGLU|GELU]] activation on the other, the two branches multiplied entrywise, and a final linear layer back to the model width. The paper proposes the recurrent block as an alternative to a global [[Multi-query attention|MQA]] layer in the temporal-mixing position of a residual block (Section 2.1, Figure 2c; Section 3): Hawk uses the recurrent block in every layer, and Griffin alternates two recurrent blocks with one local-attention block (Sections 2.3 and 3).
- **What the recurrence gate does.** The recurrence gate differs from the gates of an LSTM or a GRU. Where the Mamba selection mechanism and the GRU update gate interpolate between the previous state and the new input, the recurrence gate approximately interpolates between the standard LRU update and keeping the previous state (Section 2.4, "Gate behaviour"). The paper stresses that, unlike the usual gates, it is biased towards retaining information: it does not allow fully discarding the contribution of $h_{t-1}$, which depends on the value of $\Lambda$ (Appendix A, "Gate behaviour"). For numerical stability the paper computes $a_t$ in log-space, as $\log a_t = -c\,\mathrm{softplus}(\Lambda) \odot r_t$ (Appendix A, Eq. (6)); the note expands $\mathrm{softplus}(\Lambda) = \log(1 + \exp(\Lambda))$.
- **Initialization.** Both gate weights $\hat{W}_{\mathrm{a}}$ and $\hat{W}_{\mathrm{x}}$ are initialized with LeCun init, and $\Lambda$ so that $a^{c}$ is uniformly distributed between $0.9$ and $0.999$ at the start of training, as in Orvieto et al. (2023b) (Section 2.4).
- **Real, not complex.** Unlike the original Linear Recurrent Unit, the layer uses real algebra: the paper states that complex recurrences were not beneficial for language modelling in practice, as also observed by Gu and Dao (2023), and gives the complex-gated variant CG-LRU in Appendix B (Section 2.4).
- **Cost and state.** The RG-LRU is computed with a linear scan over the positions on device, and its gating is not compatible with the convolutional view that linear recurrences have used for efficient execution; the associative scan can still be used in principle, but it reduces the number of FLOPs without reducing the memory overhead, which is the bottleneck in practice (Section 4.2); the recurrence itself costs $O(TD)$ per layer against $O(T^2 D)$ of global attention, where $T$ is the sequence length and $D$ the model width (Section 4.3), the state has the size of the token vectors and does not grow with the sequence, and generation needs no key-value cache. These are the facts that `cost-in-length: linear` and `state: fixed` record.
- **Left empty.** `key-value-sharing` is left empty: the layer has no keys and no values, so there is nothing for the property to record.
