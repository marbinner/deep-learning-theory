---
type: concept
summary: "For long-tailed data, memorizing rare examples is necessary for the best generalization: the cost of not fitting a training example is set by the frequency prior."
home: "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]", "[[Long-tailed mixture model]]"]
aliases: [Long-tail memorization]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> On data whose subpopulation frequencies are long tailed, an algorithm that does not memorize the labels of the rare training examples pays excess generalization error, and the price of each unfitted example is computed from the frequency prior alone.

**Memorization and the long tail** is the explanation of why over-parameterized learning algorithms fit their training data, offered by [[feldman2020does]] and measured on real data by [[feldman2020what]]. The observation behind it is that natural data — images, text — are mixtures of many subpopulations whose frequencies are long tailed: most points come from a few common patterns, and a long tail of points occurs rarely or once. A point from the tail cannot be predicted from the rest of the dataset, so an algorithm that wants to be accurate on it must memorize its label. The theory says this memorization is not a failure of generalization but a requirement of it: the expected error of every algorithm exceeds the optimum by an explicit sum over the examples it does not fit, with coefficients that depend only on the frequency prior and the sample size.

Three further angles meet the same fact, that on long-tailed data the tail carries a large share of the loss, so that an algorithm that treats the tail cheaply — by not fitting it, by learning it slowly, or by being unable to fit it through noise — pays in accuracy. The first is the optimization side of the same imbalance: [[kunstner2024heavytailed]] show that under heavy-tailed class imbalance gradient descent makes slow progress on the rare classes, in proportion to their frequency, while sign descent — a proxy for Adam — is immune to it, which is one account of why adaptive methods win on language. The second is what happens when the labels of a training set are diluted with noise: [[rolnick2018robust]] measure that the number of clean examples a training set needs grows slightly faster than linearly in the noise ratio. The third is the failure mode at the other end: [[fang2021exploring]] show that at a large imbalance ratio the classifiers of the minority classes collapse together and minority test accuracy falls.

## Intuition

Think of a dataset as a bag drawn from a mixture of subpopulations. A subpopulation seen ten times tells the algorithm most of what it needs about that group; a subpopulation seen once gives a single example whose label nothing else predicts. Two cases decide the value of memorizing it. If the subpopulation is extremely rare, memorizing its one example has no significant benefit: the gain is bounded by the rarity. If the subpopulation has frequency of the order of $1/n$, where $n$ is the sample size — as a long-tailed prior does in constant weight — then a constant fraction of the dataset comes from groups of that frequency, and fitting their singletons likely improves the accuracy on the whole group. A long-tailed prior — one whose weight concentrates on small frequencies, like the Zipf distribution — puts constant weight on frequencies of the order of $1/n$, so an algorithm that refuses to fit the singletons pays excess error of constant order. Memorization of the tail is therefore not a defect of over-parameterized networks; under a long-tailed frequency distribution it is what close-to-optimal generalization requires.

A long-tailed dataset is one whose classes or subpopulations span many orders of magnitude in frequency: the head holds the common patterns, and a tail of rare ones makes up much of the data nonetheless — [[kunstner2024heavytailed]] call a dataset heavy-tailed when rare classes account for a large fraction of the data. Language is the standard example: word frequencies typically follow a power-law, and under Zipf's law the $k$-th most frequent word occurs with frequency proportional to $1/k$; rare words together account for most of the tokens of a text.

The same argument explains two phenomena the source treats as applications. Differential privacy for predictions limits how much the prediction on a point can change when its label changes, which limits the algorithm's ability to fit the singletons; the theory converts that limit into excess error, and explains why privacy costs accuracy more on long-tailed data. And the cost of not fitting an example is set by the frequency of its subpopulation, so limiting memorization hurts the rare subgroups first — the disparate effect that privacy and compression have on subgroups of image datasets.

The optimization side is how training treats the tail in the first place. A gradient-based rule scales the progress on each class by how often that class appears: [[kunstner2024heavytailed]] show that the gradient of a rare class is small because the class contributes few samples, so its weights move slowly. Under heavy-tailed imbalance this is not a small effect on the margins — the rare classes account for a large fraction of the data, so the average loss decreases slowly because most samples come from the rare classes. An update rule whose step is blind to the size of the gradient — the sign of the update, as Adam approximately computes — moves every class at the same rate in the continuous-time theorem of the source and is immune to the imbalance. On this article's reading, this is the optimization side of the same phenomenon: the tail needs to be fit, and the way the fit is computed decides how fast it happens.

The third angle is noise. When the labels of a dataset are replaced by random ones at a fixed ratio, the clean signal is diluted: the gradients of the noisy labels roughly cancel out, so the effective batch size falls and the dataset needs more clean examples to reach the same accuracy. The measurements show that the number needed grows with the noise ratio, slightly faster than linearly, and on this article's reading the price is paid in data.

## The smallest model that shows it

The smallest setting that shows the effect is a discrete domain with no structure, whose point frequencies are drawn independently from a prior list and normalized, and whose labeling function is drawn from a prior: in the setting of interest the labeling prior is hard to predict from, so a point seen once cannot be predicted from the rest. The structured version replaces the points by subpopulations with disjoint supports and long-tailed frequencies, and assumes only that the algorithm's prediction on a point of a subpopulation is close to its prediction on a fresh point of the same subpopulation. Both are stated as assumptions below, and the model that gathers them is [[Long-tailed mixture model]].

![[Point frequencies drawn independently from a prior]]

![[Labeling function drawn from a prior]]

![[Subpopulations of a long-tailed mixture]]

For the optimization side, the smallest setting is the one of [[kunstner2024heavytailed]]: $q$ classes with frequencies $\omega_1, \ldots, \omega_q$, every sample of class $k$ the same vector — the $k$-th standard basis vector — and a linear softmax map trained on the cross-entropy loss, whose continuous-time limits are gradient flow and sign descent:

![[Classes of one shared input vector with a linear softmax model]]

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

> [!notation]
> - $\delta$ — the failure probability of the privacy condition: the additive slack in the memorization limitation, as in the statement below.

![[Differential privacy for predictions forces excess error on long-tailed data]]

On the optimization side, the imbalance separates gradient flow from sign descent: the loss of a class of frequency $\omega_k$ decreases at the rate $\Theta(1/(\omega_k t))$ under gradient flow and at the rate $\Theta(\exp(-q\,t))$ under sign descent, where $q$ is the number of classes — the rate of gradient flow carries the frequency in the denominator, and the rate of sign descent does not mention it at all.

![[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]]

The source connects this to the theory above in its discussion: some form of memorization might be needed in long-tailed settings, and if training cannot even fit the data, generalization cannot be good.

On the noisy side, the measurement is that diluting a training set with uniformly random labels raises the critical number of clean examples above linear in the noise ratio:

![[Training on diluted labels raises the critical number of clean examples above linear in the noise ratio]]

At the other end of the imbalance scale, the layer-peeled model predicts and experiments confirm that the minority classifiers collapse:

![[Minority classifiers collapse to a single vector when the imbalance ratio is large]]

![[Minority collapse occurs in trained networks and lowers minority test accuracy]]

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

The optimization theorem is proved on a setting its own source calls oversimplified and biased towards sign descent: every sample of a class is the same basis vector, the problem is solvable in one large step, and the loss of every class decreases monotonically, which fails once a bias term is added. The theorem is about gradient flow and continuous-time sign descent, not about Adam with its momentum and its second-moment average; the source uses sign descent as a proxy for Adam, and its experiments — on transformers, ResNets, ViTs and linear models under heavy-tailed imbalance — show the gap across class frequencies already with full-batch deterministic gradient descent, so the gap is not caused by minibatch noise ([[kunstner2024heavytailed]]). The source's own reading is that the result captures the key difficulty of gradient descent under heavy-tailed imbalance, and that the direction of the update, not its magnitude, is what closes the gap.

The diluted-labels result is an observation, not a theorem: [[rolnick2018robust]] measure the growth of the critical clean-set size and describe it as "slightly faster than linear", with no exponent fitted or proved, and their account — that noisy gradients roughly cancel and the effective batch size falls — is supported by batch-size and learning-rate experiments rather than proved. The noise is uniform and non-adversarial: each noisy label is drawn from the same dataset's classes, independently of the image, and the source says adversarial noise behaves differently. The measurements are on MNIST and ImageNet with convolutional networks and ResNets.

The minority-collapse theorems are stated for the layer-peeled model with cross-entropy, and the experiments confirm the pattern on VGG and ResNet on FashionMNIST and CIFAR10 at a finite imbalance ratio; [[fang2021exploring]] note that the phenomenon can be attributed to the norm constraints of the model, or equivalently to weight decay, and leave open whether the minority classifiers become exactly equal at a finite ratio.

## Relation to other ideas

- [[Generalization puzzle]]: the puzzle asks why networks that fit random labels generalize on real ones; this page's theory says that on real, long-tailed data, fitting the tail is necessary.
- [[Memorization of random labels]]: the puzzle's phenomenon is that networks can fit labels that carry no information; this page's theory is about a different question — which of the fittable labels a good algorithm must fit, and what it costs when it does not.
- [[Memorization capacity]]: how much data a network can fit; the long tail theory says which of the fittable examples matter for generalization.
- [[Algorithmic stability]]: the source's memorization value averages to the [[Generalization gap (definition)|generalization gap]], so a large gap implies much memorization; the source shows that uniform prediction stability implies the memorization limitation, so Corollary 4.6 bounds such algorithms too.
- [[Long-tailed mixture model]]: the model that states the theorems above.
- [[Adaptive gradient methods]]: the phenomenon the optimization theorem explains one mechanism of — Adam's advantage on language models under heavy-tailed class imbalance.
- [[Interpolation]]: the regime in which every training label is fit exactly; the bounds above say that on long-tailed data, fitting the tail is what close-to-optimal error requires.
- [[Differential privacy and memorization]]: the same theory applied to privacy — a label-private algorithm cannot fit the singletons, and the theory prices that limitation in excess error on the tail.
- [[Neural collapse]]: the collapse of the classifier rows of a class; the minority-collapse results above are its class-imbalance form, in which the rows of the minority classes collapse together.

## References

The theory is [[feldman2020does]]; the measurements are [[feldman2020what]]; the optimization side is [[kunstner2024heavytailed]]; the diluted-labels measurement is [[rolnick2018robust]]; the minority collapse is [[fang2021exploring]].
