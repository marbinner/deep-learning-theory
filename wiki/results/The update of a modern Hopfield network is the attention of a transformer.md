---
type: result
kind: proposition
rigor: proved
provenance: published
source: "[[ramsauer2021hopfield]]"
locator: "Section 2, Eq. (10)"
summary: The update rule of a modern Hopfield network, with stored patterns read as keys and states as queries, is the softmax attention of a transformer when the inverse temperature is one over the square root of the key dimension.
assumes: ["[[Modern Hopfield network]]"]
independent-of: [data, target, objective, initialization, regime]
about: ["[[Attention mechanism]]", "[[Hopfield network]]"]
models: ["[[Hopfield network]]"]
review: draft
---

Let the stored patterns of a [[Modern Hopfield network|modern Hopfield network]] be $\omega_\mu = U^\top \kappa_\mu$ and the states be $q_j = V^\top \rho_j$, where $\kappa_\mu$ are keys, $\rho_j$ are queries, and $U$ and $V$ are the linear maps that take them into the pattern space. Let $G$ be the value map and $d_k$ the dimension of the key space, and set $\beta = 1/\sqrt{d_k}$. Then one update of the network, followed by the value map, is

$$q_j^{\text{new}} = \sum_{\mu=1}^{P} \operatorname{softmax}_\mu\bigl(\beta\, q_j^\top \omega_\mu\bigr)\, G^\top \omega_\mu ,$$

which is the attention of a transformer: the stored patterns are the keys, the states are the queries, and the patterns mapped by $G$ are the values.

```quote
The Hopfield network update rule is the attention mechanism used in transformer and BERT models (see Fig. 1). To see this, we assume $N$ stored (key) patterns $\bm{y}_{i}$ and $S$ state (query) patterns $\bm{r}_{i}$ that are mapped to the Hopfield space of dimension $d_{k}$. We set $\bm{x}_{i}=\bm{W}_{K}^{T}\bm{y}_{i}$, $\bm{\xi}_{i}=\bm{W}_{Q}^{T}\bm{r}_{i}$, and multiply the result of our update rule with $\bm{W}_{V}$. [...] If $\beta=1/\sqrt{d_{k}}$ and $\mathrm{softmax}\in\mathbb{R}^{N}$ is changed to a row vector, we obtain for the update rule Eq. (3) multiplied by $\bm{W}_{V}$: [...] The left part of Eq. (10) is the transformer attention.
```

> [!notation]
> - $U$ — the linear map from a key to a stored pattern.
> - $V$ — the linear map from a query to a state.
> - $G$ — the value map, applied to the stored patterns.
> - $\kappa_\mu$ — a key: a stored pattern before it is mapped into the pattern space.
> - $\rho_j$ — a query: a state before it is mapped into the pattern space.

## Proof

By substitution, as in [[ramsauer2021hopfield]], Section 2 and Appendix A.4. The update weight of pattern $\mu$ for state $j$ is $a_\mu = \operatorname{softmax}_\mu(\beta\, q_j^\top \omega_\mu) = \operatorname{softmax}_\mu(\beta\, \rho_j^\top V U^\top \kappa_\mu)$, which is the attention weight of key $\kappa_\mu$ for query $\rho_j$ with score scaled by $\beta$. Multiplying the update $\sum_\mu a_\mu \omega_\mu$ by $G^\top$ gives $\sum_\mu a_\mu G^\top \omega_\mu$, the attention output with values $G^\top \omega_\mu$. In matrix form the source writes it as the softmax of the scaled query-key scores times the value matrix, with its query, key and value matrices built from the same linear maps.

## Remarks

- The identity is exact and algebraic. It says that one update of the associative memory and one attention layer compute the same function of keys, queries and values; it does not say that a trained transformer stores its context as patterns or that its weights are a Hopfield energy.
- The inverse temperature is not free in the attention reading: the softmax of a transformer has the fixed scale $1/\sqrt{d_k}$. A modern Hopfield network with another $\beta$ corresponds to an attention layer with a temperature, which is a one-parameter family around the standard layer.
- The source also reads the heads of a pretrained BERT model in terms of the three kinds of energy minimum of the network ([[ramsauer2021hopfield]], Section 4 and Appendix A.5), and it builds its Hopfield layers in Section 3. Those are applications of the identity in particular models, not part of it.
- The source writes `N` for the number of patterns, `S` for the number of states, `W_K`, `W_Q` and `W_V` for the linear maps, and `ξ` for a state; this note writes $P$, $j$, $U$, $V$, $G$ and $q_j$.
