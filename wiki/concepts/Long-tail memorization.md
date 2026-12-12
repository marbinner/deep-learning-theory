---
type: concept
summary: "Why memorizing rare examples is needed for accuracy on long-tailed data: the price of not fitting the tail, the optimization side of the same imbalance, and the extra clean data a diluted dataset needs."
home: "[[Generalization]]"
prerequisites: ["[[Memorization and the long tail]]", "[[Long-tailed mixture model]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> On data whose classes are heavy tailed, memorizing rare examples is not a defect of over-parameterized training but a requirement of accuracy: in the model of [[feldman2020does]], an algorithm that leaves a singleton unfitted has an expected error bounded below the optimum by the contribution that example's subpopulation carries, training on the heavy tail makes slow progress on the rare classes unless the update rule is blind to class frequency, and a training set diluted with random labels needs a number of clean examples that grows with the noise ratio.

**Long-tail memorization** is the question of why the rare examples of a long-tailed dataset have to be memorized for the model to be accurate on the data as a whole, and what it costs when they are not. [[Memorization and the long tail]] collects the answer of [[feldman2020does]]: on data drawn from a long-tailed mixture, the expected error of every algorithm exceeds the optimum by a sum over the examples it does not fit, with a coefficient that comes from the frequency prior alone. This page takes up three angles the theory page does not cover. The first is the optimization side of the same imbalance: [[kunstner2024heavytailed]] show that under heavy-tailed class imbalance gradient descent makes slow progress on the rare classes, in proportion to their frequency, while sign descent — a proxy for Adam — is immune to it, which is one account of why adaptive methods win on language. The second is what happens when the labels of a training set are diluted with noise: [[rolnick2018robust]] measure that the number of clean examples a training set needs grows slightly faster than linearly in the noise ratio. The third is the failure mode at the other end: [[fang2021exploring]] show that at a large imbalance ratio the classifiers of the minority classes collapse together and minority test accuracy falls. The three angles meet, on this article's reading, at the fact that on long-tailed data the tail carries a large share of the loss, so an algorithm that treats the tail cheaply — by not fitting it, by learning it slowly, or by being unable to fit it through noise — pays in accuracy.

## Intuition

A long-tailed dataset is one whose classes or subpopulations span many orders of magnitude in frequency: the head holds the common patterns, and a tail of rare ones makes up much of the data nonetheless — [[kunstner2024heavytailed]] call a dataset heavy-tailed when rare classes account for a large fraction of the data. Language is the standard example: word frequencies typically follow a power-law, and under Zipf's law the $k$-th most frequent word occurs with frequency proportional to $1/k$; rare words together account for most of the tokens of a text. Two questions decide how the tail is treated.

The first is what a rare example is worth. A point that occurs once in the sample may not be predictable from the rest of the dataset, so the way to be right on it is to memorize its label; the theory prices that memorization: not fitting a singleton costs its subpopulation's contribution to the error, and a long-tailed prior puts constant weight on subpopulations whose frequency is of the order of $1/n$, so the singletons together carry a constant share of the excess error. An algorithm that refuses to memorize the tail is therefore not a better generalizer; it is a worse one, by an amount the frequency prior computes.

The second is how training treats the tail in the first place. A gradient-based rule scales the progress on each class by how often that class appears: [[kunstner2024heavytailed]] show that the gradient of a rare class is small because the class contributes few samples, so its weights move slowly. Under heavy-tailed imbalance this is not a small effect on the margins — the rare classes account for a large fraction of the data, so the average loss decreases slowly because most samples come from the rare classes. An update rule whose step is blind to the size of the gradient — the sign of the update, as Adam approximately computes — moves every class at the same rate in the continuous-time theorem of the source and is immune to the imbalance. On this article's reading, this is the optimization side of the same phenomenon: the tail needs to be fit, and the way the fit is computed decides how fast it happens.

The third angle is noise. When the labels of a dataset are replaced by random ones at a fixed ratio, the clean signal is diluted: the gradients of the noisy labels roughly cancel out, so the effective batch size falls and the dataset needs more clean examples to reach the same accuracy. The measurements show that the number needed grows with the noise ratio, slightly faster than linearly, and on this article's reading the price is paid in data.

## The smallest model that shows it

The smallest setting that shows the cost of not fitting is the unstructured discrete model of the theory page: a domain of $N$ points with no structure on it, the frequency of each point drawn independently from a prior list and normalized, and the labeling function drawn from a prior over functions. Both conditions are stated as assumptions and gathered on the model page:

![[Point frequencies drawn independently from a prior]]

![[Labeling function drawn from a prior]]

The model that turns these conditions into the excess-error bound is [[Long-tailed mixture model]], and the theorems that bound the cost of not fitting are embedded on [[Memorization and the long tail]]; this page does not restate them. For the optimization side, the smallest setting is the one of [[kunstner2024heavytailed]]: $q$ classes with frequencies $\omega_1, \ldots, \omega_q$, every sample of class $k$ the same vector — the $k$-th standard basis vector — and a linear softmax map trained on the cross-entropy loss, whose continuous-time limits are gradient flow and sign descent:

![[Classes of one shared input vector with a linear softmax model]]

## Formal statement

The necessity of memorizing the tail is the theorem of the theory page, in the unstructured model: every algorithm's expected error exceeds the optimum by a sum over the multiplicities of the examples it does not fit, with coefficients computed from the frequency prior. For the Zipf prior over $N = n = 50{,}000$ points, every unfitted example costs at least about $0.47/n$.

![[Not fitting a training example costs excess error on long-tailed data]]

With noisy labels the bound concentrates on the singletons, each weighted by the confidence margin of its label:

![[Not fitting a noisy singleton example costs its confidence margin]]

In the structured mixture model the same sum holds for every subpopulation-coupled algorithm, discounted by the strength of the coupling:

![[A long tail costs an uncoupled algorithm the same excess error]]

The coefficient of the singletons is set by the weight the frequency prior puts on frequencies of the order of $1/n$, which is what makes a long-tailed prior expensive to skip:

![[The cost of not fitting a singleton is set by the weight of frequencies on the order of one over n]]

On the optimization side, the imbalance separates gradient flow from sign descent: the loss of a class of frequency $\omega_k$ decreases at the rate $\Theta(1/(\omega_k t))$ under gradient flow and at the rate $\Theta(\exp(-q\,t))$ under sign descent, where $q$ is the number of classes — the rate of gradient flow carries the frequency in the denominator, and the rate of sign descent does not mention it at all.

![[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]]

The source connects this to the theory page in its discussion: some form of memorization might be needed in long-tailed settings, and if training cannot even fit the data, generalization cannot be good.

On the noisy side, the measurement is that diluting a training set with uniformly random labels raises the critical number of clean examples above linear in the noise ratio:

![[Training on diluted labels raises the critical number of clean examples above linear in the noise ratio]]

At the other end of the imbalance scale, the layer-peeled model predicts and experiments confirm that the minority classifiers collapse:

![[Minority classifiers collapse to a single vector when the imbalance ratio is large]]

![[Minority collapse occurs in trained networks and lowers minority test accuracy]]

The quantity the theory prices is the memorization value of a training example:

![[Label memorization (definition)]]

## Evidence and limits

The theorems of the theory page are lower bounds in a model, and their assumptions are the place to question them: the subpopulations have disjoint supports and constant labels, the algorithm does not know the realized frequencies of the subpopulations before seeing the dataset, and in the structured model the coupling condition is where the structure of the data enters — the source introduces it as the condition under which the bound still holds when the algorithm's predictions on different points of the same subpopulation are correlated, up to the adjustment for the strength of the coupling. The bounds are over the draw of the dataset and the labeling function, not for a particular trained network; [[Memorization and the long tail]] collects the empirical side of [[feldman2020what]], which measures the memorized examples and their marginal utility on MNIST, CIFAR-100 and ImageNet.

The optimization theorem is proved on a setting its own source calls oversimplified and biased towards sign descent: every sample of a class is the same basis vector, the problem is solvable in one large step, and the loss of every class decreases monotonically, which fails once a bias term is added. The theorem is about gradient flow and continuous-time sign descent, not about Adam with its momentum and its second-moment average; the source uses sign descent as a proxy for Adam, and its experiments — on transformers, ResNets, ViTs and linear models under heavy-tailed imbalance — show the gap across class frequencies already with full-batch deterministic gradient descent, so the gap is not caused by minibatch noise. The source's own reading is that the result captures the key difficulty of gradient descent under heavy-tailed imbalance, and that the direction of the update, not its magnitude, is what closes the gap.

The diluted-labels result is an observation, not a theorem: the source measures the growth of the critical clean-set size and describes it as "slightly faster than linear", with no exponent fitted or proved, and its account — that noisy gradients roughly cancel and the effective batch size falls — is supported by batch-size and learning-rate experiments rather than proved. The noise is uniform and non-adversarial: each noisy label is drawn from the same dataset's classes, independently of the image, and the source says adversarial noise behaves differently. The measurements are on MNIST and ImageNet with convolutional networks and ResNets.

The minority-collapse theorems are stated for the layer-peeled model with cross-entropy, and the experiments confirm the pattern on VGG and ResNet on FashionMNIST and CIFAR10 at a finite imbalance ratio; the source notes that the phenomenon can be attributed to the norm constraints of the model, or equivalently to weight decay, and leaves open whether the minority classifiers become exactly equal at a finite ratio.

## Relation to other ideas

- [[Memorization and the long tail]]: the theory page — the excess-error theorems of [[feldman2020does]] and the measurements of [[feldman2020what]]. This page does not restate them; it takes up the optimization side of the same imbalance, the diluted-labels measurement and the minority collapse.
- [[Long-tailed mixture model]]: the model in which the necessity theorems are stated.
- [[Adaptive gradient methods]]: the phenomenon the optimization theorem explains one mechanism of — Adam's advantage on language models under heavy-tailed class imbalance.
- [[Generalization puzzle]]: the puzzle asks why networks that fit random labels generalize on real ones; the long-tail theory says that on real, long-tailed data, fitting the tail is necessary, and the optimization side says the fit happens slowly on the tail unless the update rule is blind to frequency.
- [[Memorization of random labels]]: a different phenomenon — that a network can fit labels that carry no information, a statement about capacity; long-tail memorization is about which labels a good algorithm must fit and what it costs when it does not.
- [[Interpolation]]: the regime in which every training label is fit exactly; the theory page's bounds say that on long-tailed data, fitting the tail is what close-to-optimal error requires.
- [[Differential privacy and memorization]]: the same theory applied to privacy — a label-private algorithm cannot fit the singletons, and the theory prices that limitation in excess error on the tail.
- [[Neural collapse]]: the collapse of the classifier rows of a class; the minority-collapse results above are its class-imbalance form, in which the rows of the minority classes collapse together.

## References

The necessity theory is [[feldman2020does]] and its measurements are [[feldman2020what]]; the optimization side is [[kunstner2024heavytailed]]; the diluted-labels measurement is [[rolnick2018robust]]; the minority collapse is [[fang2021exploring]].