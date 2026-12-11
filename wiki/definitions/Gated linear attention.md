---
type: definition
kind: object
family: token-mixer
aliases: [GLA]
summary: Linear attention whose matrix-valued state is multiplied at each step by a diagonal gate computed from the token, so that the layer keeps a state of fixed size and still trains in time linear in the sequence length.
axis: architecture
source: "[[yang2024gated]]"
locator: "Section 4.1, Eq. (3), and Section 4.4"
variant-of: "[[Linear attention model (definition)]]"
mechanism: linear-attention
cost-in-length: linear
state: fixed
key-value-sharing: none
review: draft
---

A **gated linear attention** (GLA) layer is a [[Linear attention model (definition)|linear attention]] layer whose matrix-valued state is decayed at each step by a gate that is computed from the token, before the outer product of the key and the value is added:

$$Z_s = \operatorname{diag}(\alpha_s)\, Z_{s-1} + c_s^\top v_s, \qquad u_s = q_s Z_s,$$

where $Z_s \in \mathbb{R}^{d_{\text{key}} \times d_{\text{value}}}$ is the state after position $s$, $c_s$ and $v_s$ are the key and the value of position $s$, $q_s$ is its query, $u_s$ is the output, and $\alpha_s \in (0,1)^{1 \times d_{\text{key}}}$ is the gate, that is, row $j$ of the state is multiplied by entry $j$ of the gate. The gate is computed from the token vector $a_s \in \mathbb{R}^{d_{\text{model}}}$ at position $s$ by a linear layer of rank 16, followed by a sigmoid and a temperature,

$$\alpha_s = \operatorname{sigmoid}\left(a_s U_1 U_2 + \beta\right)^{1/\tau}, \qquad U_1 \in \mathbb{R}^{d_{\text{model}} \times 16}, \quad U_2 \in \mathbb{R}^{16 \times d_{\text{key}}}, \quad \tau = 16 .$$

The state has a size, $d_{\text{key}} \times d_{\text{value}}$, that does not grow with the sequence, and generating a sequence takes time linear in its length $T$; the gate is diagonal, and the layer still admits a parallel form, in which the paper splits the sequence into chunks and computes the part within a chunk as a masked product of queries and keys, which also takes time linear in $T$.

```quote
GLA has a 2D forget gate ${\mathbf{G}}_{t}\in(0,1)^{d_{k}\times d_{v}}$ that varies over time:
$${\mathbf{S}}_{t}={\mathbf{G}}_{t}\odot{\mathbf{S}}_{t-1}+{\bm{k}}_{t}^{\top}{\bm{v}}_{t},$$
where we now allow the hidden state to have varying dimensions. [...] This paper adopts a middle ground between the scalar and the fully low-rank parameterization by using ${\mathbf{G}}_{t}={\bm{\alpha}}_{t}^{\top}\mathbf{1}$. [...] where ${\bm{\alpha}}_{t}$ is parameterized via a low-rank linear layer followed by sigmoid on ${\bm{x}}_{t}$ (see §4.4). [...] For parameter-efficiency, we use a low-rank parameterization $${\bm{\alpha}}_{t}=\sigma(({\bm{x}}_{t}{\bm{W}}^{1}_{\alpha}{\bm{W}}^{2}_{\alpha}+{\bm{b}}_{\alpha})))^{\frac{1}{\tau}}\in\mathbb{R}^{1\times d_{k}},$$ where ${\bm{W}}^{1}_{\alpha}\in\mathbb{R}^{d\times 16}$, ${\bm{W}}^{2}_{\alpha}\in\mathbb{R}^{16\times d_{k}}$, and $\tau=16$ is a temperature term to encourage model to have a slower forgetting rate.
```

> [!notation]
> - $T$ — the length of the sequence, in tokens. The source writes `L`.
> - $s$ — the position in the sequence, from $1$ to $T$. The source writes `t`.
> - $a_s$ — the token vector at position $s$: the input of the layer.
> - $Z_s$ — the state after position $s$: the matrix that the tokens write their decayed outer products into and that the query reads. The source writes `S_t`.
> - $\alpha_s$ — the gate at position $s$: a row vector in $(0,1)^{1 \times d_{\text{key}}}$ that multiplies the rows of the state.
> - $u_s$ — the output at position $s$: the query applied to the state.
> - $U_1$ — the first matrix of the low-rank layer that computes the gate, from the token vector to 16 dimensions. The source writes `W^1_α`.
> - $U_2$ — the second matrix of that layer, from 16 dimensions to the gate. The source writes `W^2_α`.
> - $\beta$ — the bias of the layer that computes the gate.
> - $\tau$ — the temperature in the exponent of the gate.
> - $h$ — the number of heads of a multi-head layer.
> - $d_{\text{key}}$ — the dimension of a query and of a key. The source writes `d_k`.
> - $d_{\text{value}}$ — the dimension of a value. The source writes `d_v`.
> - $d_{\text{model}}$ — the width of the token vectors that the layer acts on. The source writes `d`.
> - $\operatorname{sigmoid}$ — the logistic sigmoid, applied entry by entry.

## Remarks

- The paper's layer is multi-head: each of its $h$ heads keeps its own state, query, key and value, with $d_{\text{key}}/h$ entries in a query or a key and $d_{\text{value}}/h$ in a value, and the outputs of the heads are concatenated, each normalized by a layer normalization, multiplied entry by entry by a gate computed from the token with a [[SiLU|Swish]] activation, and projected (Section 4.4). In the experiments $d_{\text{key}} = d_{\text{model}}/2$ and $d_{\text{value}} = d_{\text{model}}$, and a layer has about $4 d_{\text{model}}^2$ parameters, as a softmax attention layer does (Section 4.4).
- What GLA changes in [[Linear attention model (definition)|linear attention]] is the gate on the state. The source sets it against two earlier choices: [[RetNet retention|RetNet]] and TransNormerLLM multiply the state by one global decay that does not depend on the data, and [[Mamba]] builds the gate from a learnable matrix and a data-dependent vector, which makes it full rank but keeps it out of a matrix-multiply form; the diagonal data-dependent gate of GLA is the middle ground between the scalar and the fully low-rank parameterization (Section 4.1, Table 1).
- The source writes the state as `S_t`, the position as `t`, the sequence length as `L` and the width as `d`, all of which have another meaning in this wiki; the note writes $Z_s$, $s$, $T$ and $d_{\text{model}}$. It writes the gate vector as `α_t`, which the note writes $\alpha_s$, and its sigmoid as `σ`, which the note writes $\operatorname{sigmoid}$ because $\sigma$ is a standard deviation here.
