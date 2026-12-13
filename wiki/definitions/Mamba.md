---
type: definition
kind: object
family: token-mixer
summary: "A sequence model whose token mixer is a selective state-space recurrence: its step size and input and output parameters are functions of the input at each position, so it can keep or forget information by content."
axis: architecture
source: "[[gu2023mamba]]"
locator: "Sections 3.2 and 3.4"
mechanism: state-space
cost-in-length: linear
state: fixed
review: draft
---

**Mamba** is a sequence model whose token mixer is a [[Selective state space model|selective state space model]]: the step size and the input and output parameters of its recurrence are functions of the input at each position, so that it can keep or forget information by content rather than by a fixed schedule. On a sequence of $T$ inputs $e_1, \dots, e_T$ to the recurrence, for each channel $c$ and each position $s$ the layer applies the discretized linear recurrence

$$h_{c,s} = \Phi_{c,s} h_{c,s-1} + \Psi_{c,s} e_{c,s}, \qquad u_{c,s} = \gamma_s^\top h_{c,s},$$

$$\Phi_{c,s} = \exp(\Delta_{c,s} A_c), \qquad \Psi_{c,s} = (\Delta_{c,s} A_c)^{-1}\left(\exp(\Delta_{c,s} A_c) - I_N\right) \Delta_{c,s} \beta_s,$$

where $A_c \in \mathbb{R}^{N \times N}$ is a fixed diagonal matrix, $h_{c,s} \in \mathbb{R}^N$ is the state, and the input and output parameters are computed from the input at position $s$, while the step size is computed from the input and a learned parameter,

$$\beta_s = \mathrm{Linear}_N(e_s), \qquad \gamma_s = \mathrm{Linear}_N(e_s), \qquad \Delta_s = \tau_\Delta\left(\rho_\Delta + \mathrm{Broadcast}_{E d}\left(\mathrm{Linear}_1(e_s)\right)\right),$$

with $\tau_\Delta$ the softplus. The parameters now depend on the position, so the layer is time-varying and cannot be computed as one global convolution. The state has a fixed dimension $N$ per channel and the computation grows linearly in the sequence length.

A **Mamba block** combines this recurrence with the gated feed-forward projection of a transformer: a learned projection expands the token vector to two vectors of width $E d$, a convolution precedes the selective state space model on one branch, the [[SiLU]] activation acts on the other, the two are multiplied entrywise, and a learned projection returns the result to dimension $d$. Blocks are stacked homogeneously, interleaved with normalization and residual connections, with layer normalization chosen in the paper's experiments; the paper fixes $E=2$.

> [!notation]
> - $T$ — the length of the sequence.
> - $s$ — the position of a token in the sequence, from $1$ to $T$.
> - $c$ — the channel of the input vector that the recurrence acts on, from $1$ to $E d$.
> - $e_s$ — the input of the recurrence at position $s$, in $\mathbb{R}^{E d}$; $e_{c,s}$ is its entry in channel $c$.
> - $N$ — the dimension of the state of the selective state space model, per channel.
> - $A_c$ — the fixed diagonal state matrix of channel $c$.
> - $\beta_s$ — the input parameter at position $s$, a vector in $\mathbb{R}^N$ computed from the input.
> - $\gamma_s$ — the output parameter at position $s$, a vector in $\mathbb{R}^N$ computed from the input.
> - $\Delta_s$ — the step size at position $s$, a vector in $\mathbb{R}^{E d}$; $\Delta_{c,s}$ is its entry for channel $c$.
> - $\rho_\Delta$ — the learned step-size parameter added before the softplus, the paper's `Parameter`, broadcast over positions.
> - $\Phi_{c,s}$ — the discretized state transition of channel $c$ at position $s$.
> - $\Psi_{c,s}$ — the discretized input parameter of channel $c$ at position $s$.
> - $h_{c,s}$ — the state of channel $c$ at position $s$, a vector in $\mathbb{R}^N$.
> - $u_{c,s}$ — the output of channel $c$ at position $s$.
> - $\tau_\Delta$ — the softplus, the function $\log(1 + \exp(\cdot))$.
> - $\mathrm{Linear}_k$ — a learned projection to dimension $k$.
> - $\mathrm{Broadcast}$ — the map that repeats a scalar into a vector of the dimension its subscript names.
> - $E$ — the expansion factor of a Mamba block.

```quote
One method of incorporating a selection mechanism into models is by letting their parameters that affect interactions along the sequence (e.g. the recurrent dynamics of an RNN or the convolution kernel of a CNN) be input-dependent. [...] The main difference is simply making several parameters $\Delta,\bm{B},\bm{C}$ functions of the input, along with the associated changes to tensor shapes throughout. [...] We simplify this architecture by combining these two components into one, which is stacked homogenously (Figure 3). [...] We repeat this block, interleaved with standard normalization and residual connections, to form the Mamba architecture. We always fix to $E=2$ in our experiments and use two stacks of the block to match the $12D^{2}$ parameters of a Transformer’s interleaved MHA (multi-head attention) and MLP blocks.
```

## Remarks

- **What is selective.** The selection mechanism makes the step size and the input and output parameters functions of the input at each position; the state matrix stays fixed. The paper chooses `s_B(x) = Linear_N(x)`, `s_C(x) = Linear_N(x)` and `s_{\Delta}(x) = Broadcast_D(Linear_1(x))`, with the softplus as the map that produces the step and a learned step-size parameter added before it; it says the parameter can be viewed as a bias and folded into the linear projection, and initializes it from $\tau_\Delta^{-1}(\operatorname{Unif}([0.001, 0.1]))$ (Sections 3.2, 3.6 and Appendix C). It also says that selectivity in the step size is enough to make the discretized parameters selective, because those depend on the step size and the state matrix (Section 3.5.2).
- **The discretization.** The recurrence is the zero-order-hold discretization of a continuous-time linear system with a step size, and the paper gives the fixed formulas of that discretization in Section 2, Eq. (4). Its state matrix is written `A`, its input and output matrices `B` and `C`, its step `\Delta`, and its state dimension `N`; this note writes them $A_c$, $\beta_s$, $\gamma_s$, $\Delta_s$ and $N$, and writes the discretized matrices $\Phi_{c,s}$ and $\Psi_{c,s}$ where the paper writes `\overline{A}` and `\overline{B}`.
- **Why the state is fixed.** The source has a state of dimension $N$ per channel (its Figure 1 illustrates $N=4$) and computes it with a scan; at inference the model unrolls the recurrence and needs constant time per step, with no cache of previous tokens (Section 3.3 and the introduction). The entry's `state: fixed` records that the state does not grow with the sequence length.
- **Where the numbers of the block come from.** The paper says that most of a block's parameters, $3 E d^2$, are in its linear projections, $2 E d^2$ for the input projections and $E d^2$ for the output projection, and that $E=2$ in its experiments (Section 3.4). The architecture in the paper has no attention and no separate MLP block; each block repeats the same design.
- **Left empty.** The entry leaves `key-value-sharing` empty: the layer has no keys and no values, so the source states nothing that the property records.
- **The architecture and the layer.** The paper calls Mamba the architecture of stacked blocks and calls the selective SSM its inner layer; the catalogue entry is of the token mixer, so this note defines the layer and the block it sits in.