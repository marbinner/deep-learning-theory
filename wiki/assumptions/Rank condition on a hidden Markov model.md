---
type: assumption
summary: "The observation matrix and hidden-state transition matrix of the hidden Markov model have full column rank, and every hidden state has positive initial probability."
axis: data
source: "[[hsu2012spectral]]"
locator: "Condition 1"
review: draft
---

Consider an [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] with finite hidden-state set $\mathcal{S}$ of size $m$ and finite token alphabet $\mathcal{U}$. Write $P$ for its hidden-state transition matrix in the source's column-stochastic convention, $P_{j,i}=\mathbb{P}(S_{\tau+1}=s_j\mid S_\tau=s_i)$, and $M$ for its observation matrix, $M_{u,i}=\mathbb{P}(U_\tau=u\mid S_\tau=s_i)$, with initial hidden-state distribution $q_\varnothing$. The **rank condition** requires that $q_\varnothing(s_i)>0$ for every hidden state $s_i\in\mathcal{S}$, and that both $M$ and $P$ have column rank $m$.

```quote
#### Condition 1 (HMM Rank Condition) .
$\vec{\pi}>0$ element-wise, and $O$ and $T$ are rank $m$.
```

> [!notation]
> - $\mathcal{S}$ — the finite set of hidden states, of size $m$.
> - $s_i$ — the $i$-th hidden state of the model.
> - $\mathcal{U}$ — the finite token alphabet.
> - $U_\tau$ — the token emitted at time $\tau$.
> - $P$ — the hidden-state transition matrix, with entries $P_{j,i}=\mathbb{P}(S_{\tau+1}=s_j\mid S_\tau=s_i)$.
> - $M$ — the observation matrix, with entries $M_{u,i}=\mathbb{P}(U_\tau=u\mid S_\tau=s_i)$.
> - $q_\varnothing$ — the initial distribution over hidden states.
> - $\tau$ — integer time index of the process.

## Remarks

- The source writes the observation matrix as `O`, the hidden-state transition matrix as `T`, and the initial distribution as `\vec{\pi}`; here they are $M$, $P$, and $q_\varnothing$, following the wiki's notation.
- The condition rules out a hidden state whose observation distribution is a convex combination of other states' observation distributions, the case that can make a learner confuse the state with a mixture ([[hsu2012spectral]], Section 2.3).
- Under this condition, the rank of the bigram probability matrix equals the number of hidden states ([[hsu2012spectral]], Lemma 2).
