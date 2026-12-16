---
type: definition
kind: object
summary: The layer parameters of a linear transformer whose forward pass is a batched temporal-difference update on the context.
source: "[[wang2025towards]]"
locator: "Section 3.3, Eqs. (6) and (7)"
review: draft
---

The **in-context temporal-difference parameters** at depth $L$ are the $L$ pairs $(P_l^{\mathrm{TD}}, Q_l^{\mathrm{TD}})$ of the source's Eq. (6), repeated at every layer. With these parameters, the $L$-layer linear transformer on a prompt of a trajectory computes $\mathrm{TF}_L(Z_0;\theta_L^{\mathrm{TD}}) = \psi(s_{\mathrm{query}})^\top w_L$, where $w_0=0$ and the weight vector undergoes the batched temporal-difference update

$$w_{l+1}=w_l+\sum_{i}\left(r(s_i)+\gamma w_l^\top\psi(s_{i+1})-w_l^\top\psi(s_i)\right)\psi(s_i),$$

with the sum over the context transitions of the prompt. The parameters are named by the procedure they make the forward pass implement: an iteration-by-iteration temporal-difference update in context, not in weights.

```quote
Let $\theta_{L}^{\text{TD}}\doteq\quantity{P_l^\td, Q_l^\td}_{l=0,\dots,L-1}$ represent the parameters compactly.
Theorem 1 of Wang et al. (2025) proves that, given $Z_{0}$ defined in (5), it holds that $\text{TF}_{L}(Z_{0};\theta_{L}^{\text{TD}})={\left<\phi_{q},w_{l}\right>}$, where $\quantity{w_l}$ is defined as $w_{0}=0$ and

$\displaystyle w_{l+1}=w_{l}+\sum_{i=0}^{n-1}\left(R_{i+1}+\gamma w_{l}^{\top}\phi_{i+1}-w_{l}^{\top}\phi_{i}\right)\phi_{i}.$

(7)
```

> [!notation]
> - $P^{\mathrm{TD}}$, $Q^{\mathrm{TD}}$ — the value and key-query parameter matrices of a layer, defined in the source's Eq. (6); $P_l^{\mathrm{TD}}$ and $Q_l^{\mathrm{TD}}$ are those of layer $l$.
> - $\psi$ — the feature map; $\psi_i$ is shorthand for $\psi(s_i)$; the source writes it `\phi`.
> - $s$ — a state of the Markov reward process.
> - $r$ — the reward function.
> - $\gamma$ — the discount factor.
> - $Z_0$ — the input prompt of the transformer; the source writes it `Z_{0}`.
> - $\mathrm{TF}_L(Z_0;\theta)$ — the output of the $L$-layer linear transformer; the source writes it `\text{TF}_{L}`.

## Remarks

- The matrices $P_l^{\mathrm{TD}}$ and $Q_l^{\mathrm{TD}}$ are given in the source's Eq. (6): $P_l^{\mathrm{TD}}$ has a one in its bottom-right entry and zeros elsewhere, and $Q_l^{\mathrm{TD}}$ has blocks $-I_d$, $I_d$ and zeros.
- The source states the equivalence for the prompt of a trajectory in Section 3.3 and for the enumerated-state prompt in Section 4, Eq. (9); the recurrence is the same batched TD update in both.
- The source writes the reward at transition $i$ as `R_{i+1}` and defines `R_{i+1}` as $r(s_i)$ (Section 4, Eq. (8)); the recurrence above writes it $r(s_i)$.
- The source writes the number of context transitions as `n` and the query state as `s_{q}`; this note writes the query state $s_{\mathrm{query}}$ and does not reuse the wiki's $n$.
- The source writes the feature map as `\phi`; this note writes $\psi$.
