---
type: foundation
aliases: [Multi-armed bandit, Multi-armed bandit problem, Stochastic multi-armed bandit]
summary: "The simplest problem of exploring against exploiting: choosing among arms with unknown reward distributions, with logarithmic pseudo-regret bounds and a matching lower bound."
home:
  - "[[Foundations]]"
  - "[[Reinforcement learning]]"
prerequisites: ["[[Concentration inequalities]]", "[[Bayesian inference]]"]
review: draft
---

> [!claim]
> In a stochastic multi-armed bandit the player repeatedly chooses among $N$ arms whose reward distributions are unknown, and pays in pseudo-regret whenever it plays an arm whose mean reward is below the best one. For rewards in $[0,1]$, fixed positive gaps, and α-UCB with parameter $\alpha>2$, the pseudo-regret of α-UCB and Thompson sampling is of order $\log T$ in the horizon $T$, and for Bernoulli rewards no strategy that plays each suboptimal arm subpolynomially times can have a smaller asymptotic coefficient than the sum of each gap over its Kullback-Leibler divergence from the best arm.

**Multi-armed bandits** are the simplest sequential decision problem with an exploration-exploitation trade-off: a player repeatedly chooses one of $N$ arms, observes only the reward of the chosen arm, and must balance exploiting the arm that has paid best so far against exploring the others. A stochastic multi-armed bandit fixes an unknown probability distribution for the reward of each arm, and asks how the total reward lost relative to always playing the best arm grows with the number of rounds. The theory of this page is the cleanest case of the subject: for rewards in $[0,1]$, upper confidence bound algorithms and Thompson sampling achieve pseudo-regret logarithmic in the horizon $T$, and a distribution-dependent lower bound shows that for Bernoulli rewards this logarithmic growth is the best possible for a strategy that pulls each suboptimal arm only subpolynomially often ([[bubeck2012regret]], Chapters 1 and 2). The survey of Bubeck and Cesa-Bianchi presents these results together with the nonstochastic variants that this page does not develop.

## Definition

The setup is a finite set of arms, each with an unknown reward distribution on the unit interval. The player sees the reward of the arm it plays and nothing else.

![[Stochastic multi-armed bandit (definition)]]

Because the distributions are unknown, the player cannot simply play the arm with the largest mean; it has to try arms to learn their means. The cost of those trials is measured by the pseudo-regret, the expected loss against the best arm's mean reward over the horizon.

![[Pseudo-regret of a bandit algorithm]]

The definition makes the exploration cost explicit: every round in which arm $i$ is played adds $\Delta_i$ to the expected loss, so the pseudo-regret is the sum of the gaps $\Delta_i$ weighted by the expected number of plays of each suboptimal arm. In a two-armed bandit with means $0.6$ and $0.4$, the gap is $0.2$; if the player plays the weaker arm in one tenth of the rounds, the pseudo-regret is $0.02T$. The pseudo-regret is the weaker of the two regret notions of the survey: the expected regret against the arm that turns out best on the realized rewards is at least as large, and the survey notes that it cannot in general be bounded better than of order $\sqrt{T}$ ([[bubeck2012regret]], Chapter 2).

### Algorithms

Two algorithms attain logarithmic pseudo-regret in the stochastic bandit. The first adds to each arm's empirical mean an upper confidence bound that shrinks as the arm is played.

![[Alpha-UCB algorithm]]

The second, Thompson sampling, draws a mean reward for each arm from its posterior and plays the arm with the largest draw.

![[Thompson sampling]]

## Facts used in this wiki

### The upper bound for α-UCB

For rewards in $[0,1]$, the pseudo-regret of α-UCB with parameter $\alpha>2$ is bounded by a sum over the suboptimal arms, each term logarithmic in $T$ with a coefficient inverse in its gap.

![[Pseudo-regret of alpha-UCB on bounded rewards]]

The bound is instance-dependent: it sums over the arms with $\Delta_i>0$, and its coefficient grows when a suboptimal arm is close to the best arm, since $\Delta_i$ is then small. The horizon enters only through $\log T$, and the proof uses Hoeffding's lemma for the confidence interval of each arm's empirical mean and a union bound over the rounds ([[bubeck2012regret]], Section 2.2). The survey states the general two-parameter upper confidence bound theorem first and obtains this bounded-reward form as the special case with the quadratic moment bound of Hoeffding's lemma ([[bubeck2012regret]], Theorem 2.1 and Eq. (8)).

### The distribution-dependent lower bound

The logarithmic dependence on $T$ cannot be improved for Bernoulli rewards. The lower bound compares every strategy that plays each suboptimal arm subpolynomially often with the best arm through the Kullback-Leibler divergence of their Bernoulli distributions.

![[Distribution-dependent lower bound on bandit pseudo-regret]]

The coefficient is the sum over the suboptimal arms of $\Delta_i/\operatorname{KL}(\mu_i,\mu^\star)$. By the inequalities that relate the Bernoulli Kullback-Leibler divergence to the squared gap and to the Bernoulli means, this coefficient is of order $\Delta_i^{-1}$ when the gaps are small, the same order as the coefficient of the α-UCB bound above ([[bubeck2012regret]], Eq. (12) and Section 3). The survey says the two results together give a reasonably complete solution to the stochastic bandit problem, and attributes the lower bound to Lai and Robbins, whose statement is more general than Bernoulli distributions ([[bubeck2012regret]], Section 3 and Section 4).

### Thompson sampling

Thompson sampling has the same logarithmic order in $T$: Agrawal and Goyal proved the first logarithmic expected-regret bounds for it, for two arms and for any number of arms ([[agrawal2011analysis]], Theorems 1 and 2). For two arms with gap $\Delta$, the bound is $O(\log T/\Delta + 1/\Delta^3)$, which closely matches the two-armed bound of UCB1 that the paper quotes.

![[Expected regret of Thompson sampling on the two-armed bandit]]

For $N$ arms the bound is the square of the sum of $1/\Delta_i^2$, so the gaps enter with exponent $4$; the paper notes that it is optimal in its dependence on $T$ but inferior in its dependence on the gaps, where UCB1 has exponent $1$ ([[agrawal2011analysis]], Section 1.3).

![[Expected regret of Thompson sampling on the N-armed bandit]]

Like the α-UCB bound, both Thompson sampling bounds are on the expected regret against the best mean reward, which for a stochastic bandit is the pseudo-regret defined above; the paper calls it the expected total regret ([[agrawal2011analysis]], Section 1.1). The analysis is written for Bernoulli rewards and extended to arbitrary distributions on $[0,1]$ by thinning each observed reward to a Bernoulli outcome with the same mean, so that the same beta posterior update applies ([[agrawal2011analysis]], Section 1.2).

### What the bounds leave out

All the bounds above are for the stochastic model, where each arm's rewards are independent draws from a fixed distribution. The survey also treats adversarial bandits, in which an adversary chooses the reward of every arm at every round, and Markovian bandits, which it does not cover; neither model is defined or bounded on this page ([[bubeck2012regret]], Chapter 1). The lower bound of Theorem 3.3 is stated for Bernoulli distributions only, and the survey notes that the original Lai and Robbins bound is more general ([[bubeck2012regret]], Section 4). The expected regret against the best arm on the realized rewards is not the quantity bounded here, and the survey remarks that bounds on it are much harder: it fluctuates at the scale $\sqrt{T}$ ([[bubeck2012regret]], Chapter 2).

## Where it is used

- [[Thompson sampling]] is the algorithm whose two regret bounds are stated above, and its entry records the algorithm and the general posterior-sampling rule behind it.
- [[Upper confidence bound]] is the planned entry on the Reinforcement learning hub for the family of algorithms that includes α-UCB.
- [[Markov decision processes]] is the larger sequential setting in which bandit problems sit; the stochastic bandit has no state transitions, while the Markovian bandit mentioned above lets the state of the played arm change.
- [[Regret of an online optimizer]] is the different regret notion of online convex optimization, where the comparison is against the best fixed point in hindsight on a sequence of losses rather than against the best arm's mean reward.
- The [[Reinforcement learning]] hub collects this page with the theory of sequential decision making and the exploration methods that use confidence bounds and posterior sampling.
