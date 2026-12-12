---
type: paper
title: "Unifying Count-Based Exploration and Intrinsic Motivation"
authors: ["Marc G. Bellemare", "Sriram Srinivasan", "Georg Ostrovski", "Tom Schaul", "David Saxton", "Rémi Munos"]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1606.01868"
summary: "Introduces pseudo-counts derived from a density model, which generalize count-based exploration bonuses to non-tabular reinforcement learning, and uses them to explore hard Atari 2600 games."
review: draft
---

## What it shows

- **Pseudo-counts.** For a density model over a countable state space and a sequence of $n$ observations, the source defines the recoding probability of a state as the probability the model assigns to it after one further observation of the same state, and postulates a pseudo-count and a pseudo-count total that satisfy the two constraints of Eq. (1); solving them gives the pseudo-count of Eq. (2). A learning-positive model has nonnegative pseudo-counts, and when the model is the empirical distribution the pseudo-count is the visit count (Section 3.1, Definition 1 and Eqs. (1)-(2)).
- **The exploration bonus.** It adds to the reward the bonus $c_n(x,a)=\beta(\hat N_n(x)+0.01)^{-1/2}$, where $\hat N_n(x)$ is the pseudo-count of the state $x$ and $\beta>0$ is a scale factor; $\beta=0.05$ in the Double DQN experiments and $\beta=0.01$ in the A3C experiments (Section 6.1, Eq. (4); Appendix C.4).
- **The connection to intrinsic motivation.** Theorem 1 bounds information gain by prediction gain and prediction gain by the inverse square root of the pseudo-count, and the paper suggests that a bonus proportional to the inverse square root of the pseudo-count is at least as exploratory as one derived from information gain (Section 4, Theorem 1).
- **Asymptotics.** Under Assumption 1, the ratio of the pseudo-count to the empirical count converges, with the limit given by Theorem 2; for a count-based estimator with a positive prior, Corollary 1 gives a ratio that tends to one for all $x$ with $\mu(x)>0$ (Section 5).
- **Experiments.** On five hard Atari 2600 games, Double DQN with the bonus and a mixed Monte Carlo target reaches 15 rooms of Montezuma's Revenge within 50 million frames, and one run consistently achieves 6600 points by 100 million frames; A3C+ improves on A3C on at least a quarter of the 60 games (Sections 6.1 and 6.2).

> [!notation]
> - $a$ — an action.
> - $N(x,a)$ — the number of times the state-action pair $(x,a)$ has been visited; $\hat N_n(x)$ is the pseudo-count of the state $x$ after $n$ observations.
> - $\rho$ — the density model: $\rho_n(x)$ is the probability it assigns to $x$ after $n$ observations, and $\rho'_n(x)$ the recoding probability, the probability it assigns to $x$ after one further observation of $x$.
> - $\mu$ — the limiting empirical distribution of the states.
> - $\hat n$ — the pseudo-count total.
> - $\beta$ — the scale of the exploration bonus.
> - $c_n(x,a)$ — the exploration bonus added to the reward of taking action $a$ in state $x$. The source writes it `R^+_n(x,a)`.

## Limits

- The pseudo-count is derived for a countable state space; the source says it can define one in terms of probability density functions but that it is unclear whether that gives the right notion of counts for continuous spaces (Section 8).
- The asymptotic results are for a fixed infinite sequence, and Assumption 1 restricts how the density model's predictions and their rate of change relate to the empirical distribution (Section 5).
- The experiments are on Atari 2600 games only (Sections 6.1 and 6.2).
- The source does not introduce count-based exploration: it generalizes it to the non-tabular case, and its introduction reviews the tabular bonus of MBIE-EB, proportional to $N(x,a)^{-1/2}$ (Abstract; Section 1).
