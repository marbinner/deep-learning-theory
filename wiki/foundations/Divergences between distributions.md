---
type: foundation
summary: "Total variation, Kullback-Leibler, Wasserstein and others: what each measures and the inequalities between them."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A divergence measures how far one probability distribution is from another. Total variation is the largest difference in the probabilities of an event, the Kullback-Leibler divergence is an expected logarithmic ratio, the chi-squared divergence weighs squared density differences, the Hellinger distance is a bounded symmetric distance between square-root densities, and the Wasserstein distance of order one is the cheapest transport of probability mass. Inequalities bound some of them in terms of the others.

In learning theory two distributions are compared constantly: a model against the distribution that generated the data, a posterior against a prior, an output distribution against a target. A divergence is a numerical comparison with a meaning that can be bounded and interpreted. This page collects the definitions that the wiki uses and the inequalities between them. It follows the review of [[gibbs2002choosing]], which defines ten probability metrics, collects and proves bounds among them, and shows with examples that the rate of convergence of a sequence of distributions depends on the metric chosen. The definitions are given for measures on a measurable space, with sums over outcomes when the space is countable.

## Definition

**Total variation** is the most direct comparison of the probabilities that the two distributions assign to an event. It is a metric bounded between zero and one, and its coupling characterization says it is the least probability that two random variables with those distributions differ.

![[Total variation distance]]

**The Hellinger distance** measures the difference between the square roots of the densities. It is a symmetric metric, bounded between zero and the square root of two, and the source notes that it factors over independent components of product distributions.

![[Hellinger distance]]

**The chi-squared divergence** is the squared difference of the densities divided by the second density. It is not symmetric and can be infinite; it is infinite when the second distribution gives zero mass where the first gives positive mass. The source notes that the relative entropy, the Hellinger distance and the chi-squared divergence have the same asymptotic behavior up to a constant when the ratio of the densities is near one.

![[Chi-squared divergence]]

**The Kullback-Leibler divergence** is the expected logarithm of the ratio of the two distributions. It is not symmetric and not a metric, and it is infinite when the second distribution assigns zero probability to an outcome that the first gives positive probability. The source defines it for a general measurable space; the wiki's definition is for a finite set, as in [[Information theory basics]].

![[Kullback-Leibler divergence]]

A symmetric modification is the **Jensen-Shannon divergence**, the average of the two Kullback-Leibler divergences from the distributions to their mixture. It is zero exactly when the distributions agree.

![[Jensen-Shannon divergence (definition)]]

These four divergences sit in one family. An **f-divergence** is built from a convex function and the ratio of the two probabilities; the choice of that function gives the chi-squared divergence, the Kullback-Leibler divergence, the total variation distance and the square of the Hellinger distance.

![[f-divergence]]

**The Wasserstein distance** is different in kind: it compares distributions through the geometry of the space on which they live. Instead of integrating a function of the densities point by point, it measures the least expected distance that mass must move to turn one distribution into the other. The definition below is the distance of order one, with the metric itself as the cost; the wiki's [[Wasserstein distance]] is the distance of order two, used in optimal transport and its gradient flows.

![[Wasserstein distance of order one]]

## Facts used in this wiki

The divergences are nonnegative. For the Kullback-Leibler divergence this is Gibbs' inequality, which also characterizes equality: the divergence is zero exactly when the two distributions agree.

![[Gibbs' inequality]]

The first inequality controls total variation by the Kullback-Leibler divergence. The source states it for countable spaces and attributes it to earlier work (its reference list lists Kullback, 1967); here it is in the finite case used by the wiki's definitions.

![[The total variation distance bounds the Kullback-Leibler divergence from below]]

The Hellinger distance and total variation bound one another: half the squared Hellinger distance is at most total variation, and total variation is at most the Hellinger distance. The Kullback-Leibler divergence bounds the square of the Hellinger distance from above. The source notes that the mutual bounds between total variation and Hellinger distance make them generate the same topology on the space of measures.

![[Total variation and relative entropy bound the Hellinger distance]]

The chi-squared divergence bounds the Kullback-Leibler divergence from above, through the logarithm of one plus the divergence, and also bounds total variation from above by half its square root on a countable state space and, on a continuous state space, when the second distribution dominates the first.

![[The chi-squared divergence bounds relative entropy from above]]

![[The chi-squared divergence bounds total variation from above]]

The last pair of bounds compares the Wasserstein distance of order one with total variation. On a space of bounded diameter the Wasserstein distance is at most the diameter times the total variation distance; on a finite space it is also bounded below by the minimum distance between distinct points times total variation. The source notes that the reverse bound fails on an infinite space, where the Wasserstein distance can tend to zero while total variation stays at one.

![[The diameter and total variation bound the Wasserstein distance of order one]]

## Where it is used

- [[Information theory basics]] defines the Kullback-Leibler divergence on a finite set, derives the entropy from it, and defines the mutual information as the divergence between the joint distribution and the product of the marginals.
- [[Information geometry]] uses the Kullback-Leibler divergence as the quantity whose second-order expansion defines the Fisher information metric, and through it the natural gradient.
- [[PAC-Bayes bounds]] bounds the expected test error of a randomized predictor by a term in the Kullback-Leibler divergence of the posterior from a prior fixed before the data.
- [[Cross-entropy loss]] is the negative logarithm of the probability that a model assigns to a label; [[Information theory basics]] identifies the entropy as the smallest expected value of that log-loss, attained at the true distribution.
- [[Generative adversarial networks]] uses the Jensen-Shannon divergence to state the value of the game with an optimal discriminator and the Wasserstein distance of order one as a replacement that is continuous where the divergence is not.
- [[Wasserstein gradient flow]] and [[Optimal transport and Wasserstein gradient flows]] use the Wasserstein distance of order two as the geometry in which a probability distribution evolves by a gradient flow.
- [[Sampling guarantees for diffusion models]] states guarantees both in total variation distance and in the Wasserstein distance of order two.
