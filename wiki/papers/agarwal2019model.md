---
type: paper
title: "Model-Based Reinforcement Learning with a Generative Model is Minimax Optimal"
authors: ["Alekh Agarwal", "Sham Kakade", "Lin F. Yang"]
year: 2019
venue: "Proceedings of the 33rd Conference on Learning Theory (COLT 2020), PMLR 125:67-83; the arXiv record (1906.03804) carries no journal reference, and the note cites the arXiv version it reads"
arxiv: "1906.03804"
summary: "Shows that plugging an empirical MDP built from a generative model's samples into any planner returns an $\varepsilon$-optimal policy, at a sample size minimax optimal up to a logarithmic factor."
review: draft
---

> [!notation]
> - $M$ — the true discounted Markov decision process.
> - $\widehat{M}$ — the empirical MDP built from the samples of the generative model.
> - $N$ — the number of samples drawn at each state-action pair.
> - $\mathcal{S}$ — the finite state space.
> - $\mathcal{A}$ — the finite action space.
> - $\gamma$ — the discount factor.
> - $\varepsilon$ — the suboptimality tolerance of the policy.
> - $\varepsilon_{\text{opt}}$ — the accuracy with which the planner solves the empirical MDP.
> - $\delta$ — the failure probability.
> - $c$ — an absolute constant.
> - $Q^g$ — the action-value function of a policy $g$: the expected discounted return from a state and an action.
> - $V^g$ — the value function of a policy $g$: the expected discounted return from a state.
> - $g$ — a policy of the MDP.

## What it shows

- Studies the sample complexity of finding an $\varepsilon$-optimal policy in a discounted finite Markov decision process with a generative model: an oracle that returns a sample of the next state for any state-action pair given to it (Section 1, "Introduction"; Section 2, "Setting").
- Reviews Azar et al. (2012): at most $\widetilde{O}(|\mathcal{S}|\,|\mathcal{A}|/((1-\gamma)^3\varepsilon^2))$ calls to the generative model suffice to return an $\varepsilon$-optimal value function, and notes the conjecture that the techniques extend beyond $\varepsilon\in(0,1)$ (Section 1.1).
- Theorem 1: for any $\varepsilon_{\text{opt}}$-optimal policy $\widehat{g}$ of the plug-in MDP $\widehat{M}$ (one whose action values are within $\varepsilon_{\text{opt}}$ in the supremum norm of the optimal ones), if the number of samples per state-action pair satisfies $N\geq c\gamma\log(c|\mathcal{S}|\,|\mathcal{A}|(1-\gamma)^{-1}\delta^{-1})/((1-\gamma)^3\varepsilon^2)$, then with probability at least $1-\delta$, $Q^{\widehat{g}}\geq Q^\star-\varepsilon-9\varepsilon_{\text{opt}}/(1-\gamma)$ and $V^{\widehat{g}}\geq V^\star-\varepsilon-9\varepsilon_{\text{opt}}/(1-\gamma)$; in particular the plug-in policy is $\varepsilon$-optimal at this sample scale, answering the question affirmatively (Section 3, "Main results").
- The proof relies on a novel direct uniform-convergence argument for the value estimates of the sample-based MDP, rather than on variance reduction (Section 3).

## Limits

- The result is for the generative model (sampling) setting and finite state and action spaces; it says nothing about exploration from a single trajectory or about function approximation of the value function.
- The bound on the number of samples is stated for $\varepsilon\in(0,(1-\gamma)^{-1/2}]$; the paper's footnote 1 conjectures that the range of $\varepsilon$ can be broadened but does not prove it.
- The reward range is $[0,1]$; other ranges go through a standard reduction (footnote 2 of Section 2).
- The paper was published at the 33rd Conference on Learning Theory (COLT 2020), in Proceedings of Machine Learning Research 125:67–83, whose proceedings page (proceedings.mlr.press/v125/agarwal20b.html) this note reads; the arXiv record carries no journal reference. The note cites the arXiv version it reads, first version June 2019, latest revised April 2020.