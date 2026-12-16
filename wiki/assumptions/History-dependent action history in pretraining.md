---
type: assumption
summary: The model is pretrained to predict the optimal action of the query state given also a sequence of states and optimal actions from the same task.
axis: data
source: "[[lee2023supervised]]"
locator: "Section 6.1"
review: draft
---

In the history-dependent modification of pretraining, the model is conditioned not only on the query state $s_{\mathrm{query}}$ and in-context dataset $D$, but also on a sequence $\xi_k = (s_{1:k}, a^\star_{1:k})$ of states $s_{1:k}\sim\mathfrak{S}_k$ and optimal actions $a^\star_{j}\sim g^\star_\tau(\cdot\mid s_{j})$ of the same task $\tau$. The distribution $\mathfrak{S}_k$ is over sets of states and is independent of $\tau$; the source labels both the query state and the states of $\xi_k$ by the task's optimal policy. At test time, the model conditions on the history $\xi$ of states it visits and actions it takes.

```quote
We start with a modification to the pretraining of DPT. Rather than conditioning only on $s_{\text{query}}$ and $D$ to predict $a^{\star}\sim\pi^{\star}_{\tau}(\cdot|s_{\text{query}})$, we propose also conditioning on a sequence $\xi_{h}=(s_{1:h},a_{1:h}^{\star})$ where $s_{1:h}\sim{\mathfrak{S}}_{h}\in\Delta({\mathcal{S}}^{h})$ is a distribution over sets of states, independent of $\tau$, and $a^{\star}_{h^{\prime}}\sim\pi^{\star}_{\tau}(\cdot|s_{h^{\prime}})$ for $h^{\prime}\in[h]$. Thus, we use $\pi^{\star}_{\tau}$ to label both the query state (which is the prediction label) and the sequence of states sampled from ${\mathfrak{S}}_{h}$. Note that this does not require any environment interactions and hence no sampling from either $T_{\tau}$ or $R_{\tau}$.
```

> [!notation]
> - $\xi_k$ — the history of $k$ states and optimal actions, in the source written `\xi_{h}`.
> - $s_{1:k}$ — the sequence of states in the history; $s_{\mathrm{query}}$ is the query state and $s_j$ a state of the task.
> - $a^\star_{1:k}$ — the corresponding sequence of optimal actions; $a^\star_j$ is an optimal action at state $s_j$.
> - $\mathfrak{S}_k$ — the distribution over sets of states, in the source written `\mathfrak{S}_{h}`.
> - $g^\star_\tau$ — the optimal policy of task $\tau$; the source writes it `\pi^{\star}_{\tau}`.
> - $\tau$ — a task.
> - $D$ — the in-context dataset of transitions.

## Remarks

- The source says that for bandits and contextual bandits the history is empty and the modification makes no difference; for Markov decision processes, the original DPT without this history is an approximation to the history-dependent pretraining.
- The history $\xi_k$ is distinct from the in-context dataset $D$ of transitions: it contains states and optimal actions of the same task and is independent of the task distribution only through its state distribution.
- The source writes the history length as `h`; this note writes it $k$ and the optimal policy $g^\star_\tau$, because the wiki reserves $\pi$ for the circle constant.
- The condition is used in [[DPT under history-dependent pretraining matches posterior sampling]].
