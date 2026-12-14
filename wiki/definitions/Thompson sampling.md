---
type: definition
kind: procedure
family: rl-algorithm
aliases: [TS, posterior sampling, probability matching]
summary: "Sampling the unknown parameters from their posterior and acting optimally for the drawn model: in the bandit, each arm's mean is drawn from its Beta posterior and the arm with the largest draw is played."
axis: algorithm
source: "[[agrawal2011analysis]]"
locator: "Section 1 and Section 1.2, Algorithm 1"
world-model: true
action-space: [discrete]
review: draft
---

**Thompson sampling** is a procedure for sequential decision problems under uncertainty: it keeps a posterior distribution over the unknown parameters of the problem and, at each round, draws the parameters from that posterior and acts optimally for the drawn model. The source states it for the stochastic multi-armed bandit problem, in which arms are played in sequence, playing arm $i$ yields independent rewards from a fixed unknown distribution with support $[0,1]$ and mean $\mu_i$, and the goal is to maximize the expected total reward. For Bernoulli rewards its Algorithm 1 is: each arm begins with a $\mathrm{Beta}(1,1)$ prior on its mean, which is the uniform distribution on $(0,1)$; after $s_i(t)$ successes and $F_i(t)$ failures in the $s_i(t)+F_i(t)$ plays of arm $i$, the posterior on $\mu_i$ is $\mathrm{Beta}(s_i(t)+1,F_i(t)+1)$ — the update [[Bayes rule]] gives for the beta prior and the Bernoulli likelihood ([[Conjugate prior]]); at time $t$ the algorithm draws $\hat\mu_i(t)$ independently from each arm's posterior and plays

$$i(t) := \arg\max_{i} \hat\mu_i(t),$$

observes the reward $r_t$ of the arm played, and adds one to its $s_i(t)$ or its $F_i(t)$ according to whether the reward was $1$ or $0$. The source describes the algorithm as playing "an arm according to its posterior probability of being the best arm", and says it "is a member of the family of randomized probability matching algorithms"; its Algorithm 1 plays the arm with the largest posterior draw. For rewards from an arbitrary distribution on $[0,1]$ the source modifies the algorithm: after observing a reward, it performs a Bernoulli trial with that reward as its success probability and counts the trial's outcome, so that the same Beta update applies; the general rule behind the bandit case — sample the model from the posterior, act for the sample, update the posterior — is what [[russo2018tutorial]] states for online decision problems with an arbitrary action set, finite or infinite (Chapter 4, Algorithm 2); its reinforcement-learning form, when the model is the reward and the transition dynamics of a Markov decision process, is what the tutorial and the literature call posterior sampling for reinforcement learning (PSRL) (Section 7.5).

> [!notation]
> - $\mu_i$ — the mean reward of arm $i$: the expected reward of playing it, fixed but unknown. The source writes it `\mu_i`.
> - $s_i(t)$, $F_i(t)$ — the number of successes (rewards of $1$) and of failures (rewards of $0$) observed in the plays of arm $i$ up to time $t$; the source writes the two counts `S_i(t)` and `F_i(t)`, and Algorithm 1 `S_i` and `F_i`; the wiki's $S$ is the training sample ([[Notation for data and models]]), so this note writes the successes in lowercase.
> - $\hat\mu_i(t)$ — the value drawn at time $t$ for arm $i$ from the posterior of its mean. The source writes the draw `\theta_i(t)`; this note writes it $\hat\mu_i(t)$, the wiki's hat on the arm mean, because the wiki's $\theta$ is the trainable parameters of a model ([[Notation for data and models]]) and the draw is not one.
> - $r_t$ — the reward observed at time $t$, from the arm played.
> - $\mathrm{Beta}$ — the beta distribution on the interval $(0,1)$. The source writes it `\text{Beta}`.

```quote
The basic idea is to assume a simple prior distribution on the parameters of the reward distribution of every arm, and at any time step, play an arm according to its posterior probability of being the best arm. This algorithm is known as Thompson Sampling (TS), and it is a member of the family of randomized probability matching algorithms. [...] The Thompson Sampling algorithm initially assumes arm $i$ to have prior $\text{Beta}(1,1)$ on $\mu_{i}$, which is natural because $\text{Beta}(1,1)$ is the uniform distribution on $(0,1)$. At time $t$, having observed $S_{i}(t)$ successes (reward = $1$) and $F_{i}(t)$ failures (reward = $0$) in $k_{i}(t)=S_{i}(t)+F_{i}(t)$ plays of arm $i$, the algorithm updates the distribution on $\mu_{i}$ as $\text{Beta}(S_{i}(t)+1,F_{i}(t)+1)$. The algorithm then samples from these posterior distributions of the $\mu_{i}$’s, and plays an arm according to the probability of its mean being the largest. We summarize the Thompson Sampling algorithm below.

Algorithm 1 Thompson Sampling for Bernoulli bandits

$S_{i}=0,F_{i}=0$.

foreach $t=1,2,\ldots,$ do

For each arm $i=1,\ldots,N$, sample $\theta_{i}(t)$ from the $\text{Beta}(S_{i}+1,F_{i}+1)$ distribution.

Play arm $i(t):=\arg\max_{i}\theta_{i}(t)$ and observe reward $r_{t}$.

If $r=1$, then $S_{i}=S_{i}+1$, else $F_{i}=F_{i}+1$.

end foreach
```

## Remarks

- The catalogue properties. `world-model: true`: the algorithm maintains a distribution over the environment's unknowns and learns it from the rewards it observes — the source says it "maintains Bayesian priors on the Bernoulli means $\mu_i$'s" and updates them with each observed reward (Section 1.2), and [[russo2018tutorial]] describes its reinforcement-learning form, PSRL, as keeping a posterior distribution over the rewards and the transition dynamics of the MDP and solving for the optimal policy of one draw (Section 7.5). `action-space: [discrete]` follows the setting the source states the algorithm for, a fixed finite set of arms (Section 1.1, Algorithm 1); the tutorial's general form admits an action set that "could be finite, as in the case of the Bernoulli bandit, or infinite" (Chapter 4). `approach`, `on-policy`, `value-function`, `trust-region` and `baseline` are left out: the source names no value function, policy or baseline for the algorithm — it updates the posterior over the reward means and acts greedily for the draw — and none of the sources gives it any of the five `approach` values; the source calls it "a natural randomized Bayesian algorithm" and "a member of the family of randomized probability matching algorithms" (Section 1), and the tutorial calls it "posterior sampling and probability matching" (Chapter 1).
- The names. The source gives the algorithm its name, "Thompson Sampling (TS)", and places it in the family of randomized probability matching algorithms (Section 1); the tutorial says it is "also known as posterior sampling and probability matching" and was first proposed in 1933 for allocating experimental effort in two-armed bandit problems arising in clinical trials (Chapter 1). Both sources attribute it to W. R. Thompson's 1933 Biometrika paper; this wiki has not opened that paper, so the attribution is reported from these two sources and no paper note is written for it.
- The general rule. The source states the algorithm for the bandit only. [[russo2018tutorial]] states it for the general online decision problem — actions from a fixed set, outcomes from a conditional measure, a prior on the parameters — as: sample the parameters from the current distribution, apply the action that maximizes the expected reward under the sample, then condition the distribution on the observed outcome (Chapter 4, Algorithm 2), which differs from the greedy algorithm only in the sampled model against the expected one. In reinforcement learning, sampling a fresh model at every timestep does not explore deeply; sampling once per episode and holding the policy for the episode does, and keeping a posterior over the rewards and the transitions and solving for the optimal policy of one sample is "equivalent sampling from the posterior distribution of the optimal policy" — PSRL (Section 7.5).
- What the source proves about it. The source's theorems give the first logarithmic bounds on the expected regret of the algorithm for the stochastic bandit — for two arms and for any number of arms, in the gaps between the arm means and the time horizon, under the assumption that the first arm is the unique optimal arm, which the paper states is without loss of generality because adding more optimal arms can only decrease the expected regret ([[agrawal2011analysis]], Section 1.3, Appendix A). The [[Bootstrapped DQN]] entry adapts this heuristic to deep reinforcement learning with a deep network ([[osband2016deep]], which calls it "a natural adaptation of the Thompson sampling heuristic to RL").
- The source writes the prior and posterior as `\text{Beta}(1,1)` and `\text{Beta}(S_i+1,F_i+1)`, the counts as `S_i(t)` and `F_i(t)`, the draw as `\theta_i(t)`, the arm played as `i(t)` and the reward as `r_t`; this note writes the draw $\hat\mu_i(t)$ and the successes $s_i(t)$, because the wiki's $\theta$ is the trainable parameters and its $S$ the training sample ([[Notation for data and models]]), and declares `\text{Beta}` as $\mathrm{Beta}$. The adaptation of Algorithm 2 is the source's own extension to general $[0,1]$ rewards: "To our knowledge, this adaptation is new." (Section 1.2).
