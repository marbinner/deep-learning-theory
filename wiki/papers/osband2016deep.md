---
type: paper
title: "Deep Exploration via Bootstrapped DQN"
authors: ["Ian Osband", "Charles Blundell", "Alexander Pritzel", "Benjamin Van Roy"]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1602.04621"
summary: "Introduces Bootstrapped DQN: a deep Q-network keeps J heads behind bootstrap masks (all-ones in the experiments, so they share all data) and acts greedily for one head chosen per episode, learning faster than epsilon-greedy DQN on Atari."
review: draft
---

## What it shows

- **The algorithm.** Bootstrapped DQN adapts the [[Thompson sampling]] heuristic to reinforcement learning with a deep network: it keeps $J$ bootstrapped estimates of the Q-value function in parallel, each head trained against its own target network, samples one head at the start of each episode and follows the policy optimal for that sample for the duration of the episode (Section 3). The heads share the convolutional trunk of DQN and branch into $J$ fully connected heads; the gradients flowing from each head are normalized by $1/J$ (Appendix D.1). An online bootstrap masks the data each head trains on with Bernoulli flags; the paper finds the algorithm performed similarly for every sharing probability and chooses the extreme of full sharing, an ensemble with no data bootstrapping, to save minibatch passes (Section 6.1). The entry on the algorithm is [[Bootstrapped DQN]].
- **Deep exploration in chain MDPs.** On deterministic chains of increasing length that require temporally extended exploration, bootstrapped DQN is the only algorithm that "demonstrates a graceful scaling to long chains which require deep exploration", against a conservative lower bound of $99+2^{N-11}$ on the expected time to learn for any shallow exploration strategy (Section 5.1). In the same domains the paper also compares against Thompson DQN and Ensemble DQN, whose policies — one Q-value estimate followed without dithering, and a majority vote across the heads — are "totally ineffective at implementing deep exploration" (Appendix C.1). On a stochastic variant of the chain it matches the empirical regret of PSRL, a provably-efficient tabular algorithm, without knowing the tabular structure (Appendix C.2).
- **Atari.** Across the 49 Atari games of the Arcade Learning Environment, bootstrapped DQN reaches human performance on average 30% faster than DQN and improves the cumulative rewards through learning by orders of magnitude (Section 6, Section 6.3). On the AUC-100 measure of the closest prior work, averaged over its 14 games, Table 2 (Appendix D.4) gives 0.35 for this paper's own DQN, 0.29 for the prior work's reproduced DQN (DQN\*), 0.37 for its best method, Dynamic AE, 0.41 for the agent with the $1/J$ gradient normalization (Boot-DQN) and 0.62 for the variant without it (Boot-DQN+), which the source says "performs best in terms of AUC-100 metric"; Section 6.3 reports 0.62 as bootstrapped DQN's, which Table 2 gives to Boot-DQN+. Its implementation, at $K=10$ and $p=1$, ran with less than a 20% increase in wall-time over DQN (Section 6.1, footnote 4; the Introduction says "roughly 20% slower").

> [!notation]
> - $J$ — the number of value heads the agent keeps. The source writes the count `K`, the same letter it writes the head index; the wiki's $K$ is the kernel ([[Notation for data and models]]), so this note writes the count $J$.
> - $Q$ — the action value: the expected discounted return from a state and an action.
> - $N$ — the length of the chain of the exploration experiments: the number of states past the starting state, as the source writes it in the bound $99+2^{N-11}$.

## Limits

- The paper states no theory for the nonlinear algorithm: the analysis that motivates it is for the linear case, and the paper says the analysis for the linear setting "suggests that this nonlinear approach will work well so long as the distribution $\{Q^{1},..,Q^{K}\}$ remains stochastically optimistic [...] or at least as spread out as the 'correct' posterior" (Section 5.2). The paper offers no analysis for the nonlinear case, so what it reports for it is empirical.
- The diversity of the heads rests on random initialization of the network weights as a prior, which the paper says "is effective for our experimental setting, but will not work in all situations"; it may be necessary to maintain a more rigorous prior, "potentially through the use of artificial prior data" (Section 5.2).
- In the Atari experiments the heads share all the data, "so they are not actually a traditional bootstrap at all" (Appendix D.3); the paper offers several theories for why the heads still stay diverse and says "more research is needed to examine exactly where/when this data sharing is important".
- On most games where DQN does not reach human performance, bootstrapped DQN does not solve the problem by itself: in Frostbite the agent reaches the second level much faster than DQN but network instabilities crash the performance, and in Montezuma's Revenge the agent reaches the first key after 20m frames but does not properly learn from the experience (Section 6.2).
- The peak final performance is similar to previous benchmarks; the gains are in learning speed and cumulative rewards (Section 6.3, Appendix D.4). The benefit of the $1/J$ gradient normalization is also not universal: without it the agent typically learns faster but is somewhat prone to premature and suboptimal convergence, and the paper says "it is not entirely clear whether this represents an improvement for all settings" (Appendix D.2).
- The arXiv record of the paper carries no journal reference; the published version is in the Advances in Neural Information Processing Systems 29 (NIPS 2016), as the proceedings page of that year lists it.