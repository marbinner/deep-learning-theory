---
type: paper
title: "Does Learning Require Memorization? A Short Tale about a Long Tail"
authors: [Vitaly Feldman]
year: 2020
venue: "Proceedings of the 52nd Annual ACM SIGACT Symposium on Theory of Computing (STOC 2020)"
arxiv: "1906.05271"
doi: 10.1145/3357713.3384290
summary: Gives a model in which memorization of labels is necessary for close-to-optimal generalization on long-tailed data, quantifies the cost of not fitting the training data, and shows that differential privacy costs accuracy.
review: draft
---

## What it shows

- Defines label memorization as the increase in the probability of predicting a training label correctly when that example is in the training set but not when it is removed (Definition 4.1), shows that the average memorization value equals the expected generalization gap (Lemma 4.2), and that an algorithm that cannot predict a label from the rest of the dataset must memorize it to fit it (Lemma 4.3). See [[Label memorization (definition)]].
- In a model where the domain is unstructured and the frequencies of the points are drawn independently from a prior and normalized, any algorithm's expected generalization error exceeds the optimum by a sum over multiplicities of points not fitted in the training set, with coefficients determined by the frequency prior (Theorem 2.3). See [[Not fitting a training example costs excess error on long-tailed data]].
- With label noise, the cost of not fitting a singleton example is its confidence margin times the coefficient of the singleton multiplicity (Theorem 2.4). See [[Not fitting a noisy singleton example costs its confidence margin]].
- The cost of not fitting is significant when the frequency prior puts weight on the order of $1/n$ (Lemma 2.6 lower-bounds the coefficient by that weight), and is negligible when the prior has no weight on those frequencies in the sense of Lemma 2.7, which upper-bounds the coefficient by twice the threshold below the empty interval. See [[The cost of not fitting a singleton is set by the weight of frequencies on the order of one over n]].
- In a mixture model with disjoint subpopulations, subpopulation-coupled algorithms pay the same cost, discounted by the strength of the coupling (Theorem 3.2), and approximately margin-maximizing linear classifiers in high dimension are subpopulation-coupled when the sampled points are independent in the sense of the source's condition with high probability (Theorem 3.5). See [[A long tail costs an uncoupled algorithm the same excess error]].
- A differentially label-private algorithm cannot memorize well, and on long-tailed data its expected error exceeds the optimum by an explicit amount (Theorem 4.8); the same holds for uniform prediction stability. See [[Differential privacy for predictions forces excess error on long-tailed data]].
- Computes, for a ten-class Zipf-prior example, that the cost of limited memorization is larger for smaller samples ($\approx 0.035$ at $10{,}000$ examples against $\approx 0.015$ at $50{,}000$) and for harder problems ($\approx 0.031$ with $25{,}000$ subpopulations against $\approx 0.015$), and is more than twice higher for a smaller subgroup of a mixture, matching the empirical findings on differential privacy and model compression the paper cites (Section 4.4).

## Limits

The model of Section 2 is over an unstructured discrete domain in which individual points carry probability mass; the paper says its direct application to high-dimensional problems with exponentially small point probabilities makes little sense and treats that case through the mixture model of Section 3. The cost results are lower bounds on the excess error over the optimum in a model where the distribution and the labeling function are drawn from priors, not bounds for a particular algorithm on a particular dataset. The coupling condition of the mixture model is assumed, and the paper shows only that it holds for nearest-neighbour-like rules and, under an independence condition on the sampled points, proves it for approximately margin-maximizing linear classifiers; it says deep networks are likely to exhibit it, without proving it. The empirical support the paper cites for the long-tailedness of image and text data is other works' measurements of subpopulation frequencies.
