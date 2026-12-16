---
type: paper
title: "A Spectral Algorithm for Learning Hidden Markov Models"
authors: ["Daniel Hsu", "Sham M. Kakade", "Tong Zhang"]
year: 2012
venue: "Journal of Computer and System Sciences 78(5):1460-1480"
arxiv: "0811.4413"
summary: "Gives a spectral algorithm for learning an observable representation of a hidden Markov model from observation triples under a rank condition, with polynomial sample guarantees."
review: draft
---

## What it shows

- Assumes a hidden Markov model with a known number of hidden states, an observation matrix, a hidden-state transition matrix, and a positive initial distribution, obeying the rank condition that the observation and transition matrices both have full column rank (Section 2.3, Condition 1).
- Shows the range of the bigram probability matrix equals the range of the observation matrix under the rank condition (Lemma 2), and constructs an observable representation from probability tables over one, two, and three observations that reproduces all sequence probabilities and gives recursive conditional updates (Section 3.2, Lemmas 3 and 4).
- Gives the LearnHMM algorithm, which estimates the one-, two-, and three-observation probability tables from independent observation triples, takes the left singular vectors of the empirical bigram matrix corresponding to as many largest singular values as there are hidden states (the hidden-state count is an input, though the paper notes it may be tuned by cross-validation), and forms the observable representation from empirical moments (Section 4.1).
- Proves that with a number of samples scaling polynomially in the hidden-state count, the smallest singular values of the observation and bigram matrices, the horizon, and $n_0(\varepsilon_0)$, with no explicit dependence on vocabulary size (which enters only implicitly through spectral properties and $n_0$), the learned model's joint sequence probabilities are within a stated additive error in $L_1$ with high probability (Theorem 6), and that under a further stochasticity condition its conditional next-observation predictions have bounded expected KL error (Theorem 7).

> [!notation]
> - $\varepsilon_0$ — the error tolerance in the definition of the auxiliary sample-size term of Theorem 6.
> - $n_0(\cdot)$ — auxiliary function appearing in the sample-size bound of Theorem 6.

## Limits

- The analysis assumes the number of hidden states is known and the rank condition of Condition 1 holds; the sample bounds depend on the smallest singular values of the observation matrix and the bigram probability matrix (Section 2.3 and Theorems 6 and 7).
- The algorithm learns an observable representation, not the original hidden-state transition and observation matrices, and its predictions are not guaranteed to lie in the unit interval without post-processing (Section 4.1).
- The sample-complexity analysis treats independent observation triples for convenience and the conditional bound adds a positivity condition on all token-labeled transitions (Section 4.1 and Condition 3).
