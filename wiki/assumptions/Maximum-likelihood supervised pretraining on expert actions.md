---
type: assumption
summary: The pretrained algorithm is the maximizer of the empirical log-likelihood of expert actions over the algorithm class, averaged over the offline trajectories.
axis: objective
source: "[[lin2023transformers]]"
locator: "Section 3, Eq. (3)"
review: draft
---

Let $\{D_T^i\}_{i=1}^n$ be $n$ offline trajectories, each augmented with expert actions $\bar a_t^i$ generated from an expert algorithm $\mathsf{Alg}_E$. The pretrained algorithm is the maximizer of the log-likelihood of the expert actions over the algorithm class $\{\mathsf{Alg}_\theta\}_{\theta\in\Psi}$:

$$\widehat\theta = \arg\max_{\theta\in\Psi} \frac{1}{n}\sum_{i=1}^n \sum_{t\in[T]} \log \mathsf{Alg}_\theta(\bar a_t^i \mid D_{t-1}^i, s_t^i).$$

The assumption fixes the objective: supervised pretraining by maximum likelihood of the expert action. It does not require the algorithm class to be induced by transformers.

```quote
In supervised pretraining, we are given ${n}$ i.i.d offline trajectories $\{{D}^{i}_{T}=({s}^{i}_{1},{a}^{i}_{1},{r}^{i}_{1},\ldots,{s}^{i}_{T},\allowbreak{a}^{i}_{T},\allowbreak{r}^{i}_{T})\}_{i=1}^{n}\sim_{iid}\mathbb{P}_{\Lambda}^{{\mathsf{Alg}}_{0}}$ from the interaction of ${\mathsf{M}}^{i}\sim_{iid}{\Lambda}$ with an offline algorithm ${\mathsf{Alg}}_{0}$. Given an expert algorithm ${\mathsf{Alg}}_{{E}}$, we augment each trajectory ${D}_{{T}}^{i}$ by $\{{\overline{a}}_{t}^{i}\sim_{iid}{\mathsf{Alg}}_{{E}}(\cdot|{D}_{t-1}^{i},{s}_{t}^{i})\}_{t\in[{T}]}$. Supervised pretraining maximizes the log-likelihood over the algorithm class $\{{\mathsf{Alg}}_{\theta}\}_{{\theta}\in{\Theta}}$

$\displaystyle{\widehat{\theta}}=\argmax_{{\theta}\in{\Theta}}\frac{1}{{n}}\sum_{i=1}^{n}\sum_{t=1}^{T}\log{\mathsf{Alg}}_{\theta}({\overline{a}}^{i}_{t}|{D}_{t-1}^{i},{s}^{i}_{t}).$

(3)
```

> [!notation]
> - $D_t^i$ — the $i$-th offline trajectory up to step $t$, of states, actions and rewards $(s_t,a_t,r_t)$; $D_T^i$ is the whole trajectory.
> - $T$ — the number of rounds or steps of a trajectory.
> - $s_t$ — the state at step $t$ of a trajectory.
> - $a_t$ — the action at step $t$ of a trajectory.
> - $r_t$ — the reward at step $t$ of a trajectory.
> - $\bar a_t^i$ — the expert action at step $t$ of trajectory $i$.
> - $\mathsf{Alg}$ — an algorithm in the class; $\mathsf{Alg}_\theta$ is the algorithm parameterized by $\theta$, mapping a partial trajectory and a state to a distribution over actions, and $\mathsf{Alg}_E$ the expert algorithm.
> - $E$ — the label of the expert algorithm.
> - $\Psi$ — the parameter space of the algorithm class; the source writes it `{\Theta}`.
> - $\widehat\theta$ — the argument of the maximum, which defines the pretrained algorithm.

## Remarks

- The source states that when the expert algorithm is the context algorithm (Algorithm Distillation), the expert action is the action already in the trajectory; when the expert outputs the optimal action of the MDP, the procedure is Decision-Pretrained Transformers.
- This objective is the same maximum-likelihood objective as [[Decision-pretrained transformer|DPT]]'s Eq. (2), written over the whole trajectory rather than over the query state alone.
- The condition fixes the estimator; the statistical result [[Supervised pretraining imitates the reduced expert algorithm with a reward gap bounded by covering number and distribution ratio]] is about the maximizer itself, not about an optimizer that finds it in finite time.
