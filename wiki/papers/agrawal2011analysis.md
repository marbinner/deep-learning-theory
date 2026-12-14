---
type: paper
title: "Analysis of Thompson Sampling for the multi-armed bandit problem"
authors: ["Shipra Agrawal", "Navin Goyal"]
year: 2011
venue: "Proceedings of the 25th Annual Conference on Learning Theory (COLT), PMLR 23:39.1-39.26, 2012; the arXiv record (1111.1797) carries no journal reference"
arxiv: "1111.1797"
summary: "Proves the first logarithmic bounds on the expected regret of Thompson Sampling for the stochastic multi-armed bandit: it states the algorithm for Bernoulli and general [0,1] rewards and bounds the regret for two arms and for N arms."
review: draft
---

## What it shows

- **The algorithm, and a new extension.** The paper states Thompson Sampling for Bernoulli bandits (its Algorithm 1): each arm carries a $\mathrm{Beta}(1,1)$ prior on its success probability, updated to $\mathrm{Beta}(s_i+1, F_i+1)$ with the observed successes and failures; each round it draws $\hat\mu_i(t)$ from each posterior and plays the arm with the largest draw. For rewards from an arbitrary distribution on $[0,1]$ it introduces an adaptation that it says is new to its knowledge: after observing a reward $\tilde{r}_t$, the algorithm performs a Bernoulli trial with success probability $\tilde{r}_t$ and counts the trial's outcome, so the same Beta update applies (its Algorithm 2). The entry on the algorithm is [[Thompson sampling]].
- **Logarithmic regret, two arms.** For the stochastic two-armed bandit with gap $\Delta = \mu_1 - \mu_2$, the expected regret in time $T$ is $O\bigl(\frac{\log T}{\Delta} + \frac{1}{\Delta^3}\bigr)$ (Theorem 1), the first logarithmic bound for Thompson Sampling; the paper says its bound "closely matches" that of UCB1 in the two-armed case.
- **Logarithmic regret, $N$ arms.** For the stochastic $N$-armed bandit with gaps $\Delta_i = \mu_1 - \mu_i$, the expected regret in time $T$ is at most $O\bigl(\bigl(\sum_{a=2}^{N}\frac{1}{\Delta_a^2}\bigr)^2 \log T\bigr)$ (Theorem 2). The paper says the bound is optimal in its dependence on $T$ but "inferior in terms of the constant factors and dependence on $\Delta$": the exponent of the gaps is $4$ against UCB1's $1$. The proofs are written for Bernoulli bandits; the adaptation of Algorithm 2 lets them carry to general $[0,1]$ rewards with the same means.
- **The algorithm's origin.** The paper attributes Thompson Sampling to W. R. Thompson's 1933 paper on comparing two unknown probabilities from two samples, calls it "a natural randomized Bayesian algorithm" and "a member of the family of randomized probability matching algorithms", and notes that although the algorithm assumes priors, the analysis applies to the prior-free stochastic bandit model, the priors acting as "a tool employed by the TS algorithm to encode the current knowledge about the arms" (Section 1).

> [!notation]
> - $\mu_i$ — the mean reward of arm $i$, for a Bernoulli arm its success probability. The source writes it `\mu_i`.
> - $\mathrm{Beta}$ — the beta distribution on the interval $(0,1)$. The source writes it `\text{Beta}`.
> - $s_i$, $F_i$ — the number of successes and of failures observed in the plays of arm $i$; the source writes them `S_i` and `F_i`, and the wiki's $S$ is the training sample ([[Notation for data and models]]), so this note writes the successes in lowercase.
> - $\hat\mu_i(t)$ — the value drawn at time $t$ for arm $i$ from the posterior of its mean. The source writes the draw `\theta_i(t)`; this note writes it $\hat\mu_i(t)$, the wiki's hat on the arm mean, because the wiki's $\theta$ is the trainable parameters of a model ([[Notation for data and models]]).
> - $\tilde{r}_t$ — the reward observed at time $t$ in Algorithm 2, before the thinning step; the source writes it `\tilde{r}_{t}`.
> - $T$ — the time horizon.
> - $N$ — the number of arms.
> - $\Delta$ — the gap between the mean of the best arm and the mean of another arm: $\Delta = \mu_1 - \mu_2$ for two arms, and $\Delta_i = \mu_1 - \mu_i$ for the $i$th of $N$ arms, arm $1$ being the best.
> - $a$ — the index the sum of Theorem 2 runs over: the suboptimal arms $2$ to $N$.

## Limits

- The analysis is for the stochastic multi-armed bandit problem only: fixed unknown reward distributions with support in $[0,1]$, i.i.d. rewards, immediate observation. The theorems assume that the first arm is the unique optimal arm; the paper states this is without loss of generality because adding more optimal arms can only decrease the expected regret (Section 1.3, Appendix A). The paper considers no Markov decision processes, no delay beyond the remark that TS handles delayed feedback well experimentally, and no bounds for the Bayesian setting with known priors.
- The regret bounds are worst-case in the gaps and hold for the general Algorithm 2 as well as the Bernoulli Algorithm 1; the paper gives no finite-time or PAC-style guarantees ("Other performance measures include PAC-style guarantees; we do not consider those measures here", Section 1.1).
- The arXiv record carries no journal reference and no DOI, and the paper as posted on arXiv names no venue; the paper was published at the 25th Annual Conference on Learning Theory (COLT 2012), in Proceedings of Machine Learning Research 23:39.1-39.26, whose proceedings page this note reads. The note cites the arXiv version it reads (first version 2011-11-08, latest 2012-04-09, "This version corrects some minor errors, and reorganizes some content").