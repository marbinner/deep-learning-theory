---
type: paper
title: "Does Learning Require Memorization? A Short Tale about a Long Tail"
authors: [Vitaly Feldman]
year: 2020
venue: "Proceedings of the 52nd Annual ACM SIGACT Symposium on Theory of Computing (STOC 2020), pp. 954-959"
arxiv: "1906.05271"
doi: 10.1145/3357713.3384290
summary: Shows that on data drawn from a long-tailed mixture of subpopulations, achieving close-to-optimal error requires memorizing the labels of rare examples, and derives the accuracy cost of differential privacy and of limits on memorization.
review: draft
---

## What it shows

- Section 2.2: the model. The domain $X$ is unstructured, the labels come from a prior $\mathcal{F}$ over functions, and the frequency of each point is drawn independently from a prior $\pi$ over frequencies and normalized; the long tail is a property of $\pi$.
- Section 2.3, Theorem 2.3: for every learning algorithm and every dataset, the error conditioned on the dataset exceeds the optimal error conditioned on the dataset by a sum over multiplicities of the number of examples that the algorithm does not fit, weighted by $\tau_\ell$, which measures how much a point that appears $\ell$ times contributes to the distribution. The weights $\tau_\ell$ depend only on the frequency prior and $n$, and averaging over the sample gives the same bound in expectation.
- Section 2.4, Theorem 2.4: with noisy labels, the same bound holds for singleton examples, weighted by the confidence margin by which the observed label is the most likely one.
- Section 2.5 and Section 4.2: for a long-tailed prior such as Zipf's, the weights are of order $1/n$, and an algorithm that limits how much it can memorize has excess error of order one; equivalently, an optimal algorithm must memorize $\Omega(n)$ labels.
- Section 4.1, Definition 4.1: label memorization is the difference between the probability that the algorithm predicts the observed label of an example when the example is in the dataset and when it is removed.
- Section 4.1, Lemma 4.2: the average memorization value equals the expected generalization gap, up to a term of order $1/n$, so a large gap means that a significant fraction of labels is memorized.
- Section 4.2, Definition 4.5 and Corollary 4.6: an algorithm whose memorization value is at most $\gamma$ on every example and dataset has excess error at least the weight of the singletons times the label uncertainty minus $\gamma$.
- Section 4.3, Definition 4.7 and Theorem 4.8: for an $(\varepsilon,\delta)$-differentially label-private prediction algorithm, the probability of predicting a label is at most $\mathrm{e}^\varepsilon$ times the largest prior probability of that label plus $\delta$; consequently, on the long-tailed model the excess error is at least the weight of the singletons times $1 - \mathrm{e}^\varepsilon \lVert \mathcal{F}(x_i \mid S^{\setminus i}) \rVert_\infty - \delta$.
- Section 4.4: the cost of limited memorization is larger for smaller subgroups, which the paper works out for a mixture of two Zipf populations.

> [!notation]
> - $\tau_\ell$ — the weight of an example that appears $\ell$ times: the expected frequency of a point given that it appears $\ell$ times in the sample.
> - $\gamma$ — the bound on the label memorization value of a memorization-limited algorithm.
> - $\varepsilon$ — the privacy parameter: the bound on the multiplicative change in the probability of an output.
> - $\delta$ — the failure probability: the additive amount by which the multiplicative guarantee may be violated.

## Limits

- The main theorems are for an unstructured finite domain in which each point is a subpopulation, or for mixture models under a coupling condition; the paper says the continuous case needs the coupling assumption and gives linear predictors as an example.
- The bounds are for the expected error over a random frequency prior and a random labelling prior, not for a worst-case distribution.
- The privacy result is for a weaker notion than $(\varepsilon,\delta)$-differential privacy: label privacy for the prediction at a fixed input. The paper says the bound extends to subpopulations with $\ell$ observed examples through group privacy, and that it is a lower bound, not a statement that every private algorithm loses exactly this much.
- The paper does not report experiments of its own; it cites empirical work on differentially private training and on the long tail.
