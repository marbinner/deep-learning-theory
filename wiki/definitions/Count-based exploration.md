---
type: definition
kind: procedure
family: rl-algorithm
summary: "An exploration method that adds to the reward a bonus which decreases with the number of times a state has been visited, using pseudo-counts from a density model when states are not tabular."
axis: algorithm
source: "[[bellemare2016unifying]]"
locator: "Section 3.1, Eqs. (1)-(2); Section 6.1, Eq. (4)"
world-model: false
action-space: [discrete]
review: draft
---

**Count-based exploration** is an exploration method for reinforcement learning that adds to the reward a bonus which decreases with the number of times a state has been visited, so that rarely visited states are worth more than familiar ones. In the tabular case the bonus is proportional to $N(x,a)^{-1/2}$, where $N(x,a)$ is the number of times the state-action pair $(x,a)$ has been visited. To use the same idea when states are not tabular, the source replaces the visit count with a **pseudo-count** $\hat N_n(x)$ derived from a density model $\rho$ over states. With $\rho_n(x)$ the probability that the model assigns to $x$ after $n$ observations and $\rho'_n(x)$ the probability it assigns to $x$ after one further observation of $x$, the pseudo-count and the pseudo-count total $\hat n$ satisfy

$$\rho_n(x)=\frac{\hat N_n(x)}{\hat n}, \qquad \rho'_n(x)=\frac{\hat N_n(x)+1}{\hat n+1},$$

so that

$$\hat N_n(x)=\frac{\rho_n(x)\,(1-\rho'_n(x))}{\rho'_n(x)-\rho_n(x)}=\hat n\,\rho_n(x),$$

and the bonus the source adds is

$$c_n(x,a)=\beta\bigl(\hat N_n(x)+0.01\bigr)^{-1/2},$$

with $\beta>0$ a scale factor. The bonus is added to the environment's reward, and the agent is trained on the sum.

> [!notation]
> - $a$ — an action.
> - $N(x,a)$ — the number of times the state-action pair $(x,a)$ has been visited.
> - $\hat N_n(x)$ — the pseudo-count of the state $x$ after $n$ observations: an estimate, derived from a density model, of the number of times $x$ has been visited.
> - $\hat n$ — the pseudo-count total.
> - $\rho$ — the density model: $\rho_n(x)$ is the probability it assigns to $x$ after $n$ observations, and $\rho'_n(x)$ the recoding probability, the probability it assigns to $x$ after one further observation of $x$.
> - $\mu$ — the limiting empirical distribution of the states.
> - $\beta$ — the scale of the exploration bonus; $0.05$ in the source's Double DQN experiments and $0.01$ in its A3C experiments.
> - $c_n(x,a)$ — the exploration bonus added to the reward of taking action $a$ in state $x$. The source writes it `R^+_n(x,a)`.

```quote
We now postulate two unknowns: a pseudo-count function ${\hat{N}}_{n}(x)$, and a pseudo-count total ${\hat{n}}$. We relate these two unknowns through two constraints:
$$\rho_{n}(x)=\frac{{\hat{N}}_{n}(x)}{{\hat{n}}}\qquad\rho^{\prime}_{n}(x)=\frac{{\hat{N}}_{n}(x)+1}{{\hat{n}}+1}.$$
(1)
In words: we require that, after observing one instance of $x$, the density model’s increase in prediction of that same $x$ should correspond to a unit increase in pseudo-count. The pseudo-count itself is derived from solving the linear system (1):
$${\hat{N}}_{n}(x)=\frac{\rho_{n}(x)(1-\rho^{\prime}_{n}(x))}{\rho^{\prime}_{n}(x)-\rho_{n}(x)}={\hat{n}}\rho_{n}(x).$$
(2)
[...]
From 60 games available through the Arcade Learning Environment we selected five “hard” games, in the sense that an $\epsilon$-greedy policy is inefficient at exploring them. We used a bonus of the form
$$R^{+}_{n}(x,a):=\beta({\hat{N}}_{n}(x)+0.01)^{-1/2},$$
(4)
where $\beta=0.05$ was selected from a coarse parameter sweep.
```

## Remarks

- The source applies the bonus to two agents: [[Double DQN]], a value-based method trained from an experience replay memory (Section 6.1), and [[Asynchronous advantage actor-critic]] (A3C), an actor-critic method (Section 6.2). `approach` and `on-policy` are therefore left empty: the source states both settings, so no single value is the method's. `value-function` is left empty too: the bonus itself learns no value function, and the Q-function of Double DQN and the critic of A3C are the agents', not the bonus's.
- `world-model` is false: the density model is over states and is not a forward model of transitions (Section 2), and the source says that pseudo-counts do not rely on learning a forward model of the transition or reward (Section 4). The tabular MBIE-EB method that the source reviews in its introduction is model-based, with empirical reward and transition functions; the pseudo-count method it proposes is not.
- `action-space` is discrete: the experiments are on the games of the [[Arcade Learning Environment]], whose action space is the 18 discrete actions of the joystick ([[bellemare2013arcade]], Section 2.2).
- The source uses $\beta=0.05$ for Double DQN and $\beta=0.01$ for A3C, with the constant 0.01 added inside the inverse square root (Section 6.1, Eq. (4); Appendix C.4).
- The source writes the state `x`, the state-action pair `(x,a)`, the pseudo-count `\hat{N}_n(x)`, the pseudo-count total `\hat{n}`, the density model `\rho`, the recoding probability `\rho'_n(x)` and the scale `\beta`; this note keeps them.
- The pseudo-count is the visit count when the density model is the empirical distribution, and for a count-based estimator with a positive prior the ratio of the pseudo-count to the visit count tends to one for all $x$ with $\mu(x)>0$, where $\mu$ is the limiting empirical distribution (Section 3.1; Section 5, Corollary 1).
- The source reviews the tabular count-based bonus of MBIE-EB, proportional to $N(x,a)^{-1/2}$, in its introduction, and its own method generalizes count-based exploration to non-tabular states (Abstract; Section 1). It does not introduce count-based exploration.
- `trust-region` and `baseline` are left empty: the source states neither as part of the exploration method.
