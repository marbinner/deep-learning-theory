---
type: concept
summary: "A mixture of subpopulations whose frequencies are long-tailed, in which memorization of rare examples is necessary for close-to-optimal generalization."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
explains: []
status: partial
review: draft
---

> [!claim]
> In a mixture of subpopulations whose frequencies are long-tailed, an algorithm that does not memorize the labels of the rare examples pays excess error over the optimum, discounted by how strongly the algorithm couples predictions on a point to predictions on the rest of its subpopulation, and the cost is set by the weight of the prior on frequencies of the order of one over the sample size.

The **long-tailed mixture model** is the setting in which [[feldman2020does]] proves that memorization is necessary for close-to-optimal generalization. The data is a mixture of $N$ subpopulations with disjoint supports, the mixture coefficients are drawn from a frequency prior, and the labeling function is constant on each subpopulation, drawn from a prior over such functions; the algorithm is assumed to predict on a point close to how it predicts on the rest of that point's subpopulation. What makes the cost of not fitting significant is that the frequency prior is long tailed.

## Intuition

A dataset of $n$ samples from a long-tailed mixture contains subpopulations from which only a single example was observed. To fit such a singleton example the algorithm must memorize its label whenever the label cannot be predicted from the rest of the dataset — a condition the model holds in its setting of interest, where the labeling prior is rich or computationally hard enough that the algorithm cannot predict the label of a significant fraction of the points without observing them (Section 1.1), and which the noisy setting covers by assuming the observed label is the most likely one by a margin. Memorizing a singleton from an extremely rare subpopulation is worthless, but memorizing a singleton from a subpopulation with frequency of the order of $1/n$ improves the accuracy on the whole subpopulation and reduces the generalization error by that order. A long-tailed prior puts enough weight on frequencies of that order that an algorithm which skips the singletons pays excess error of constant order. The model turns this trade-off into a lower bound on the excess error of every algorithm.

## The smallest model that shows it

The model is a pair of conditions on the data and the target. The mixture condition fixes the inputs and the labels together:

![[Subpopulations of a long-tailed mixture]]

The unstructured form of the model drops the subpopulations and keeps a discrete domain with no structure on it, whose point frequencies are drawn independently from a prior list and whose labeling function is drawn from a prior over functions:

![[Point frequencies drawn independently from a prior]]

![[Labeling function drawn from a prior]]

## Formal statement

The cost of not fitting is stated by the two theorems below. The first is for the unstructured model: every algorithm's expected error exceeds the optimum by the sum over multiplicities of the mislabeled points, weighted by coefficients that depend only on the frequency prior and the sample size.

![[Not fitting a training example costs excess error on long-tailed data]]

The second is for the mixture model, and discounts the cost by the strength of the coupling between the predictions on a point and the predictions on a fresh point of the same subpopulation.

![[A long tail costs an uncoupled algorithm the same excess error]]

The source computes the coefficients for the Zipf prior over $N = n = 50{,}000$ points: every example the learner does not fit costs at least about $0.47/n$, and with the expected fraction of samples that appear once about $17\%$, an algorithm that does not fit well is suboptimal by about $7\%$ (Section 1.1, Overview).

## Evidence and limits

The model is a proof, not a measurement. Its assumptions are strong: the subpopulations have disjoint supports, the labels are constant on each subpopulation, and the coupling condition is assumed rather than proved for deep networks — the source shows it holds for nearest-neighbour-like rules, proves it for approximately margin-maximizing linear classifiers under an independence condition on the sampled points, and says deep networks are likely to exhibit it without proving it. The cost results are lower bounds on the excess error over the optimum in a model where the distribution and the labeling function are drawn from priors, not bounds for a particular algorithm on a particular dataset. The empirical support for the long-tailedness of the frequencies is other works' measurements of subpopulation frequencies in image and text datasets, which the source cites rather than measures.

[[feldman2020what]] tests the predictions of the theory on real data: it estimates the memorization value and the influence of training examples on MNIST, CIFAR-100 and ImageNet, and finds that the memorized examples have higher marginal utility than a random set of the same size, and that many memorized training examples determine individual test examples. It does not test the assumptions of the model, such as the form of the frequency prior.

## Relation to other ideas

- [[Memorization of random labels]]: the puzzle that motivated the question — networks fit labels that carry no information — and the answer this model gives for real labels: on long-tailed data, fitting a rare label is not noise-fitting but the only way to predict its subpopulation.
- [[Memorization capacity]]: how much data a model can memorize; the model here says which of the memorizable examples are worth memorizing for generalization.
- [[Label memorization (definition)]]: the quantity the theorems bound: an algorithm that cannot predict a label without observing it must memorize it to fit it.
- [[Generalization puzzle]]: the classical reading treats fitting the training data as a danger sign; this model shows that on long-tailed data not fitting it has a precise, unavoidable cost.

## References

The model is Section 4 of [[feldman2020does]].

- [[Subpopulations of a long-tailed mixture]]
- [[Point frequencies drawn independently from a prior]]
- [[Labeling function drawn from a prior]]
