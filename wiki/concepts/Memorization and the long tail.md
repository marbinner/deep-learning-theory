---
type: concept
summary: "For long-tailed data, memorizing rare examples is necessary for the best generalization: the cost of not fitting a training example is set by the frequency prior."
home: "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> On data whose subpopulation frequencies are long tailed, an algorithm that does not memorize the labels of the rare training examples pays excess generalization error, and the price of each unfitted example is computed from the frequency prior alone.

**Memorization and the long tail** is the explanation of why over-parameterized learning algorithms fit their training data, offered by [[feldman2020does]] and measured on real data by [[feldman2020what]]. The observation behind it is that natural data — images, text — are mixtures of many subpopulations whose frequencies are long tailed: most points come from a few common patterns, and a long tail of points occurs rarely or once. A point from the tail cannot be predicted from the rest of the dataset, so an algorithm that wants to be accurate on it must memorize its label. The theory says this memorization is not a failure of generalization but a requirement of it: the expected error of every algorithm exceeds the optimum by an explicit sum over the examples it does not fit, with coefficients that depend only on the frequency prior and the sample size.

## Intuition

Think of a dataset as a bag drawn from a mixture of subpopulations. A subpopulation seen ten times tells the algorithm most of what it needs about that group; a subpopulation seen once gives a single example whose label nothing else predicts. Two cases decide the value of memorizing it. If the subpopulation is extremely rare, memorizing its one example has no significant benefit: the gain is bounded by the rarity. If the subpopulation has frequency of the order of $1/n$, where $n$ is the sample size — as a long-tailed prior does in constant weight — then a constant fraction of the dataset comes from groups of that frequency, and fitting their singletons likely improves the accuracy on the whole group. A long-tailed prior — one whose weight concentrates on small frequencies, like the Zipf distribution — puts constant weight on frequencies of the order of $1/n$, so an algorithm that refuses to fit the singletons pays excess error of constant order. Memorization of the tail is therefore not a defect of over-parameterized networks; under a long-tailed frequency distribution it is what close-to-optimal generalization requires.

The same argument explains two phenomena the source treats as applications. Differential privacy for predictions limits how much the prediction on a point can change when its label changes, which limits the algorithm's ability to fit the singletons; the theory converts that limit into excess error, and explains why privacy costs accuracy more on long-tailed data. And the cost of not fitting an example is set by the frequency of its subpopulation, so limiting memorization hurts the rare subgroups first — the disparate effect that privacy and compression have on subgroups of image datasets.

## The smallest model that shows it

The smallest setting that shows the effect is a discrete domain with no structure, whose point frequencies are drawn independently from a prior list and normalized, and whose labeling function is drawn from a prior: in the setting of interest the labeling prior is hard to predict from, so a point seen once cannot be predicted from the rest. The structured version replaces the points by subpopulations with disjoint supports and long-tailed frequencies, and assumes only that the algorithm's prediction on a point of a subpopulation is close to its prediction on a fresh point of the same subpopulation. Both are stated as assumptions below, and the model that gathers them is [[Long-tailed mixture model]].

![[Point frequencies drawn independently from a prior]]

![[Labeling function drawn from a prior]]

![[Subpopulations of a long-tailed mixture]]

## Formal statement

The central result bounds the excess error of every algorithm by a sum over the multiplicities of the examples it does not fit. In the unstructured model the coefficients depend only on the marginal frequency distribution and the sample size; for the Zipf prior over $50{,}000$ points, every unfitted example costs at least about $0.47/n$.

![[Not fitting a training example costs excess error on long-tailed data]]

In the noisy setting only the singletons matter, each weighted by its confidence margin:

![[Not fitting a noisy singleton example costs its confidence margin]]

The mixture version discounts each term by the coupling strength of the algorithm:

![[A long tail costs an uncoupled algorithm the same excess error]]

The two lemmas that set the size of the singleton coefficient say what makes a prior long tailed in the sense that matters: the coefficient is at least a constant times the weight the frequency prior puts on frequencies of the order of $1/n$, and at most twice a threshold when the prior has no weight there.

![[The cost of not fitting a singleton is set by the weight of frequencies on the order of one over n]]

Privacy limits memorization: a differentially label-private algorithm is $(\exp(\varepsilon) - 1 + \delta)$-memorization limited, and the theory prices that limitation in excess error.

![[Differential privacy for predictions forces excess error on long-tailed data]]

The definition the statements rest on is the memorization value of a training example:

![[Label memorization (definition)]]

## Evidence and limits

The theory is a lower bound in a model, and the model's assumptions are the place to question it. The subpopulations have disjoint supports and constant labels, the frequencies are drawn from a prior the algorithm does not see, and the coupling condition — the only place the structure of the data enters — is expected for nearest-neighbour-like rules and, under an independence condition on the sampled points, is proved for approximately margin-maximizing linear classifiers in high dimension; deep networks are likely to exhibit it without being proved so. The bounds are over the draw of the dataset and the labeling function, not for a particular trained network.

The empirical side is [[feldman2020what]], which measures the predictions of the theory on MNIST, CIFAR-100 and ImageNet with a subsampled estimator that needs only $O(1/\sigma^2)$ training runs per example:

![[Subsampled influence values are estimated by a few training runs]]

![[Memorized examples have higher marginal utility than random ones]]

![[Many memorized training examples determine single test examples]]

![[Memorization is present in the representation before the final layer]]

The measurements are the evidence the source itself claims for the theory: the memorized examples carry the marginal utility, individual test examples are determined by single memorized training examples, and most of the memorization lives in the representation before the final layer. The source says its results "clearly support the key ideas of the long tail theory"; it does not test the model's assumptions, such as the form of the frequency prior — that judgment is the writer's, from what the experiments measure.

## Relation to other ideas

- [[Generalization puzzle]]: the puzzle asks why networks that fit random labels generalize on real ones; this page's theory says that on real, long-tailed data, fitting the tail is necessary.
- [[Memorization of random labels]]: the puzzle's phenomenon is that networks can fit labels that carry no information; this page's theory is about a different question — which of the fittable labels a good algorithm must fit, and what it costs when it does not.
- [[Memorization capacity]]: how much data a network can fit; the long tail theory says which of the fittable examples matter for generalization.
- [[Algorithmic stability]]: the source's memorization value averages to the [[Generalization gap (definition)|generalization gap]], so a large gap implies much memorization; the source shows that uniform prediction stability implies the memorization limitation, so Corollary 4.6 bounds such algorithms too.
- [[Long-tailed mixture model]]: the model that states the theorems above.

## References

The theory is [[feldman2020does]]; the measurements are [[feldman2020what]].
