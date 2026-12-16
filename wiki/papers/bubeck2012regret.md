---
type: paper
title: "Regret Analysis of Stochastic and Nonstochastic Multi-armed Bandit Problems"
authors: ["Sébastien Bubeck", "Nicolò Cesa-Bianchi"]
year: 2012
venue: "Foundations and Trends in Machine Learning, 5(1), 1-122"
arxiv: "1204.5721"
doi: "10.1561/2200000024"
summary: "A survey of regret analysis for stochastic and adversarial multi-armed bandits, from the stochastic model and UCB to distribution-dependent lower bounds and variants."
review: draft
---

## What it shows

- **The stochastic bandit model and regret.** Defines the stochastic multi-armed bandit with reward distributions on the unit interval, expected regret and pseudo-regret, and mentions the adversarial and Markovian models, of which the survey develops the adversarial one but does not cover the Markovian one (Chapter 1). The entry is [[Stochastic multi-armed bandit (definition)]].
- **Upper confidence bound strategies.** States the general two-parameter UCB strategy under a two-sided moment condition on the reward distributions, proves a pseudo-regret bound logarithmic in the horizon for a confidence parameter above two, and specializes it to α-UCB with rewards in the unit interval (Section 2.2, Theorem 2.1 and Eq. (8)).
- **Distribution-dependent lower bound.** For Bernoulli rewards, any strategy whose expected number of plays of a suboptimal arm is subpolynomial satisfies that the limit inferior of the pseudo-regret over the logarithm of the horizon is at least the sum over suboptimal arms of the gap over the Bernoulli Kullback-Leibler divergence (Section 3, Theorem 3.3, attributed to Lai and Robbins 1985).
- **Variants and context.** Discusses improved constants, KL-UCB, distribution-free bounds, high-probability bounds, ε-greedy, Thompson sampling and heavy-tailed rewards (Section 4), then adversarial bandits and contextual and linear bandits in later chapters (Chapters 3 to 7).

## Limits

- The survey treats stochastic and adversarial bandits and their variants; it does not analyse Markovian bandits, and points to other surveys and monographs for them (Chapter 1).
- The upper bound of Theorem 2.1 is stated for pseudo-regret, the weaker regret against the best arm in expectation; the survey notes that one generally cannot bound expected regret better than of order the square root of the horizon because of the order of magnitude of typical random fluctuations (Chapter 2).
- The lower bound of Theorem 3.3 is restricted to Bernoulli reward distributions; the survey notes that Lai and Robbins proved it more generally (Section 4).
