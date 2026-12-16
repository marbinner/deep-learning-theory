---
type: definition
kind: procedure
axis: [algorithm, objective]
summary: Pretrain a causal transformer by supervised prediction of the task's optimal action from a query state and an in-context dataset of transitions, with no parameter updates at test time.
source: "[[lee2023supervised]]"
locator: "Section 3, Eq. (2)"
review: draft
---

A **decision-pretrained transformer** (DPT) is a causal transformer $M_\theta$ trained to predict an optimal action $a^\star$ of a task $\tau$ from a query state $s_{\mathrm{query}}$ and an in-context dataset $D$ of transitions from that task, by minimizing the expected loss over the pretraining distribution

$$\min_\theta \mathbb{E}\sum_{j\in[N]} \ell\!\left(M_\theta(\cdot\mid s_{\mathrm{query}}, D_j), a^\star\right),$$

with $\ell$ the negative log-likelihood of the optimal action. Here $D_j$ is the partial dataset of the first $j$ transitions. The procedure fixes the algorithm, which is pretraining a causal transformer and, at test time, using its distribution over actions without parameter updates, and the objective, which is the negative log-likelihood of the optimal action.

```quote
Given the
in-context dataset $D$ and a query state $s_{\text{query}}$, we can train a model to predict the optimal action $a^{\star}$ in response simply via supervised learning. Let $D_{j}=\{(s_{1},a_{1},s^{\prime}_{1},r_{1}),\ldots,(s_{j},a_{j},s^{\prime}_{j},r_{j})\}$ denote the partial dataset up to $j$ samples. Formally, we aim to train a causal GPT-2 transformer model $M$ parameterized by $\theta$, which outputs a distribution over actions $\mathcal{A}$, to minimize the expected loss over samples from the pretraining distribution:

$\displaystyle{\textstyle\min_{\theta}\mathbb{E}_{P_{pre}}\sum_{j\in[n]}\ell\left(M_{\theta}(\cdot\ |\ s_{\text{query}},D_{j}),a^{\star}\right)}$

(2)

Generally, we set the loss to be the negative log-likelihood with $\ell(M_{\theta}(\cdot\ |s_{\text{query}},D_{j}),a^{\star}):=-\log M_{\theta}(a^{\star}\ |\ s_{\text{query}},D_{j})$. This framework can work for both discrete and continuous $\mathcal{A}$. For our experiments with discrete $\mathcal{A}$, we use a softmax parameterization for the distribution of $M_{\theta}$, essentially treating this as a classification problem.
```

> [!notation]
> - $M_\theta$ — the causal transformer with parameters $\theta$, which outputs a distribution over actions.
> - $\tau$ — a task, specified by a Markov decision process.
> - $D$ — the in-context dataset of transitions from $\tau$: tuples $(s_j,a_j,s_j',r_j)$; the source writes its size as `n`.
> - $N$ — the number of transitions in the in-context dataset.
> - $s$ — a state of the task; $s_j$ is the state of the $j$-th transition.
> - $a$ — an action; $a_j$ is the action of the $j$-th transition.
> - $r$ — a reward; $r_j$ is the reward of the $j$-th transition.
> - $s_{\mathrm{query}}$ — a query state at which the optimal action is to be predicted.
> - $a^\star$ — the action label of the query state, sampled from the optimal policy of $\tau$.
> - $P_{\mathrm{pre}}$ — the pretraining distribution over tasks, datasets, query states and action labels; the source writes it `P_{pre}`.

## Remarks

- At test time the parameters of $M_\theta$ are not updated: online, the model's actions and the rewards it observes are appended to $D$ episode by episode, and the model conditions on the growing dataset. The source says this is the key distinction of the testing phase.
- The source's pretraining distribution factorizes into a distribution over tasks, a distribution over in-context datasets given the task, a distribution over query states, and the optimal policy's distribution over action labels; the conditions on the task distribution and the optimal-action labels are stated separately.
- DPT differs from [[Algorithm distillation]] in what it predicts: AD predicts the action the source RL algorithm takes from the history, while DPT predicts an optimal action of the task from a dataset of its transitions. [[lin2023transformers]] place both in one framework by choice of expert algorithm.
