---
type: definition
kind: object
family: token-mixer
variant-of: "[[S4]]"
summary: "A state space layer whose step size and input and output parameters are computed from the input at each position, so that it is time-varying and is computed by a scan in time linear in the sequence length."
axis: architecture
source: "[[gu2023mamba]]"
locator: "Sections 2 and 3.2"
mechanism: state-space
cost-in-length: linear
state: fixed
review: draft
---

A **selective state space model** (S6) is a [[state space model layer]] whose step size and input and output parameters are functions of the input at each position, in place of the fixed parameters of a time-invariant state space model. On a sequence of token vectors $e_1, \dots, e_T$ in $\mathbb{R}^{Ed}$, for each channel $c$ and each position $s$ the layer applies the discretized linear recurrence

$$h_{c,s} = \Phi_{c,s} h_{c,s-1} + \Psi_{c,s} e_{c,s}, \qquad u_{c,s} = \gamma_s^\top h_{c,s},$$

$$\Phi_{c,s} = \exp(\Delta_{c,s} A_c), \qquad \Psi_{c,s} = (\Delta_{c,s} A_c)^{-1}\left(\exp(\Delta_{c,s} A_c) - I_N\right)\Delta_{c,s}\beta_s,$$

where $A_c \in \mathbb{R}^{N \times N}$ is a diagonal matrix that does not depend on the input and $h_{c,s} \in \mathbb{R}^N$ is the state of the channel. The input and output parameters are projections of the token, and the step size is a projection of the token added to a learned parameter and passed through the softplus,

$$\beta_s = \mathrm{Linear}_N(e_s), \qquad \gamma_s = \mathrm{Linear}_N(e_s), \qquad \Delta_s = \tau_\Delta\left(\rho_\Delta + \mathrm{Broadcast}_{E d}\left(\mathrm{Linear}_1(e_s)\right)\right),$$

with $\tau_\Delta$ the softplus. Because $\Delta_s$, $\beta_s$ and $\gamma_s$ depend on the position, the layer is time-varying, cannot be written as one global convolution, and is computed by a scan; it keeps a state of fixed dimension $N$ per channel, and the computation grows linearly in the sequence length.

```quote
One method of incorporating a selection mechanism into models is by letting their parameters that affect interactions along the sequence (e.g. the recurrent dynamics of an RNN or the convolution kernel of a CNN) be input-dependent. Algorithms 1 and 2 illustrates the main selection mechanism that we use. The main difference is simply making several parameters $\Delta,\bm{B},\bm{C}$ functions of the input, along with the associated changes to tensor shapes throughout. In particular, we highlight that these parameters now have a length dimension $L$, meaning that the model has changed from time-invariant to time-varying. [...] This loses the equivalence to convolutions (3) with implications for its efficiency, discussed next. We specifically choose $s_{B}(x)=\mathsf{Linear}_{N}(x)$, $s_{C}(x)=\mathsf{Linear}_{N}(x)$, $s_{\Delta}(x)=\mathsf{Broadcast}_{D}(\mathsf{Linear}_{1}(x))$, and $\tau_{\Delta}=\mathsf{softplus}$, where $\mathsf{Linear}_{d}$ is a parameterized projection to dimension $d$.
```

> [!notation]
> - $T$ — the length of the sequence.
> - $s$ — the position of a token in the sequence, from $1$ to $T$.
> - $E$ — the expansion factor of a Mamba block.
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
> - $g_s$ — the gate of the recurrence in the special case of the remarks: the logistic sigmoid of a linear map of the input at position $s$.

## Remarks

- **The selection mechanism.** The source calls the model S6, because it is an S4 model with a selection mechanism and is computed with a scan (Remark 3.1), and it makes the step size and the input and output parameters functions of the input while the state matrix stays fixed (Section 3.2). It says that selectivity in the step size is enough to make the discretized transition and input parameter selective, because those depend on the step size and the state matrix, and that making the state matrix selective is left out for simplicity (Section 3.5.2).
- **The recurrence.** The discretization is the zero-order hold of a continuous-time linear system, with the fixed formulas of Eq. (4), applied to each channel of the input (Section 2). The source writes the state matrix `A`, the input and output parameters `B` and `C`, the step size `\Delta`, the discretized transition `\overline{A}` and the discretized input parameter `\overline{B}`; this note writes them $A_c$, $\beta_s$, $\gamma_s$, $\Delta_s$, $\Phi_{c,s}$ and $\Psi_{c,s}$, because `B` is the batch size and `C` the keys of an attention layer in this wiki. It writes the input as `x`, the output as `y` and the number of channels as `D`, which is $E d$ in the block; this note writes the token vector $e_s$ and the output $u_{c,s}$, because $x$ and $y$ are the input and the label.
- **Connection to gating.** With a state dimension of one, a state matrix of $-1$, an input parameter of $1$, $s_\Delta$ a linear map and $\tau_\Delta$ the softplus, the recurrence is a gated linear recurrence $h_{1,s} = (1 - g_s)h_{1,s-1} + g_s e_{1,s}$ whose gate $g_s$ is the logistic sigmoid of a linear map of the input (Theorem 1, Section 3.5.1).
- **Cost.** The time-varying recurrence cannot be computed as a convolution, so the source computes it with a parallel scan, keeping the expanded state in the fast memory of the accelerator and recomputing it in the backward pass; the resulting layer uses time and memory linear in the sequence length (Section 3.3 and Appendix D).
- **Left empty.** The entry leaves `key-value-sharing` empty: the layer has no keys and no values, so the source states nothing that the property records.
- **Relation to S4.** The entry is a variant of the [[S4]] layer: it keeps a diagonal state matrix and a state of fixed size, and changes the step size and the input and output parameters from fixed to input-dependent (Sections 2 and 3.2).
