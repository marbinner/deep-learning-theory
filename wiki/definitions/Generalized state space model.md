---
type: definition
kind: object
summary: "A state space model whose state update is a fixed map of the previous state and the current token, with no dependence of the update on the position."
axis: architecture
source: "[[jelassi2024repeat]]"
locator: "Section 2.1, Generalized state space models"
review: draft
---

A **generalized state space model** is a sequence model with a finite state space $\mathcal{S}$: an initial state $s_0$, an update rule $q : \mathcal{S} \times \mathbb{D} \to \mathcal{S}$ and an output function $r : \mathcal{S} \to \mathbb{D}$ over a dictionary $\mathbb{D}$ of tokens. On an input $x_1, \dots, x_T$ the state at step $t$ is $s_t = q(s_{t-1}, x_t)$, and the output token is $r(s_t)$; a sequence-to-sequence model is obtained by feeding each output back as the next input. The input-dependent memory of the model is the number of bits $\log \lvert \mathcal{S} \rvert$ needed to encode a state; its parameters and the run time of the update are not restricted. The class contains state space models such as S4 and Mamba, recurrent networks, linear attention and parallel recurrent models.

```quote
A state space ${\mathcal{S}}$ is some finite set. We denote by $\mathrm{mem}({\mathcal{S}})$ the number of bits required to encode the states of ${\mathcal{S}}$, namely $\mathrm{mem}({\mathcal{S}})=\log(\left\lvert{\mathcal{S}}\right\rvert)$. A generalized state space model (GSSM) is a sequence model defined by an update rule $u:{\mathcal{S}}\times{\mathbb{D}}\to{\mathcal{S}}$ and some output function $r:{\mathcal{S}}\to{\mathbb{D}}$. Let $s_{0}\in{\mathcal{S}}$ be some initial state.
```

> [!notation]
> - $\mathcal{S}$ — the finite set of states of the model.
> - $\mathbb{D}$ — the dictionary of tokens that the model reads and writes.
> - $s_t$ — the state after reading the first $t$ tokens.
> - $q$ — the update rule that maps a state and a token to the next state.
> - $r$ — the output function that maps a state to a token.
> - $T$ — the length of the input sequence.
> - $\mathrm{mem}(\mathcal{S})$ — the number of bits needed to encode a state: the logarithm of the size of the state space.

## Remarks

- The definition fixes only the input-dependent memory. The source says this leaves the number of parameters and the run time of the update unconstrained, which strengthens a lower bound proved under it (Remark 2.1).
- The source's $\mathrm{mem}(\mathcal{S})$ is written here as $\log \lvert \mathcal{S} \rvert$; the base of the logarithm is immaterial to the bounds and is taken to be two in the paper's counting of bits.
- The class is broader than the [[state space model layer]]: it includes any model whose state is finite and updated one token at a time, however the update is computed.
