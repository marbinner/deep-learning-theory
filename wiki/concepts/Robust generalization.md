---
type: concept
summary: "Why adversarially robust classifiers need more samples than standard ones, and when accuracy and robustness cannot be had together at all."
home: "[[Generalization]]"
prerequisites: ["[[Adversarial examples]]"]
frameworks: []
models: ["[[Gaussian mixture classification]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A classifier that has to be right on a whole ball around each input is solving a harder statistical problem than one that has to be right at the input: in a two-Gaussian model it needs of order the perturbation radius squared times the square root of the dimension times as many samples, and in some distributions no number of samples gives both accuracy and robustness.

**Robust generalization** is the behaviour of a classifier's error against an adversary that may move each test input within an allowed set, as a function of the number of training samples, set beside its error without an adversary. The quantity is the [[Robust classification error|robust classification error]], and the subject is how it compares with the standard classification error: whether a classifier that is accurate on the data distribution is also accurate on the perturbations of it, and what it costs to make it so. The question is a statistical one, separate from the question of how to find a robust classifier: a defence can lower the robust training error and leave the robust test error where it was, and a dataset can be too small for robustness however good the training procedure.

## Intuition

The two errors measure different things. The standard error counts the inputs on which the classifier is wrong, weighted by how likely they are. The robust error counts an input as wrong when the classifier is wrong anywhere in the ball around it, so it is the measure of a set of inputs that the classifier has to get right on a whole neighbourhood, not at a point. The two coincide when the classifier is correct on every allowed perturbation of every fresh input, and being constant on each ball is one way for that to happen, not the only one.

Two costs follow, and they are different in kind.

The first is a cost in samples. Being right in a neighbourhood is a stronger requirement than being right at the points of the sample, so the number of samples that pins the classifier down to a given accuracy is larger. In the Gaussian model the robust error falls more slowly in $n$ than the standard error: the 1% error that one sample reaches without an adversary needs at least a constant times $\varepsilon^2\sqrt{d}/\log d$ samples against one.

The second is a cost in accuracy, and it does not go away with more data. If the label is carried by a feature that the adversary can move, then a classifier that reads that feature is accurate and fragile; a classifier that ignores it is robust and less accurate. The trade-off is then a property of the distribution, and the two goals cannot both be met by any classifier, whatever the number of samples.

## The smallest model that shows it

The smallest setting in which the cost in samples can be computed exactly is the [[Gaussian model of robust classification]]: two spherical Gaussian clouds around opposite class means of norm $\sqrt{d}$, with noise variance $\nu$ around each mean. The task is easy without an adversary, and the source shows that one sample is enough for 1% error.

![[One sample suffices for standard classification of the Gaussian model]]

With an adversary the picture changes. The source's lower bound holds for every learning algorithm and every classifier, linear or not, and it says that with noise variance of order $\sqrt{d}$ the robust error stays at one half until the number of samples is of order the perturbation radius squared times $\sqrt{d}$ over the logarithm of the dimension.

![[Robust classification of a Gaussian mixture needs of order the square root of the dimension samples]]

The mechanism is a posterior argument. Given the sample, the posterior on the class mean is a Gaussian whose variance is $\nu/(\nu+n)$ per coordinate and whose mean is the sample mean shrunk by the factor $n/(\nu+n)$. The posterior on a fresh example of the positive class is a Gaussian around that mean, and the one on a fresh example of the negative class is the same Gaussian around its negative, so the two are translates of one centred Gaussian. The adversary shifts each of the two to the origin by its own mean, and since the classifier's two decision regions partition the space, one of them holds at least half of that centred Gaussian, so at least half of the fresh examples of one class are misclassified. The perturbation is the posterior mean, up to sign, a standard normal vector shrunk by the factor $\sqrt{n/(\nu+n)}$: it stays inside the $\ell_\infty$ ball of radius $\varepsilon$ for every number of samples up to of order $\varepsilon^2\sqrt{d}/\log d$ when $\nu$ is of order $\sqrt{d}$. The source stresses that this one perturbation works for all algorithms and all architectures at once, so the difficulty is not in the training procedure.

## Formal statement

The lower bound above is nearly matched by an upper bound: the sample mean, weighted by the labels, is robust from a number of samples of the same order, so the cost in the Gaussian model is known up to a factor of the logarithm of the dimension.

![[The class-weighted mean is robust in the Gaussian model from of order the square root of the dimension samples]]

The cost in accuracy is a separate statement, and it needs a different distribution: one in which a single coordinate is correlated with the label and all the others carry only a weak signal.

![[Any classifier with high standard accuracy has low robust accuracy on the model with weakly correlated features]]

The upper bound above makes the lower one nearly tight. The trade-off theorem says that in another distribution no classifier is both accurate and robust: its bound holds for every classifier, whatever its form and however many samples it saw, and the source says that it survives the limit of infinite data.

## Evidence and limits

The cost in samples appears in trained networks too. The source trains convolutional networks on MNIST, CIFAR-10 and SVHN against a projected gradient descent adversary on nested subsets of each training set, and reports that for a fixed test accuracy the robust one needs more samples than the standard one.

![[Adversarially robust accuracy needs more samples than standard accuracy on image datasets]]

The cost in samples is not a property of the task alone, and the data distribution can remove it. In a Bernoulli model on the hypercube, whose two classes are opposite vertices and whose coordinates each agree with their vertex with probability one half plus a bias, a linear classifier needs, when the bias is a fixed multiple of the inverse fourth root of the dimension and the radius is below three times the bias, of order the perturbation radius squared times the dimension, over the logarithm of the dimension, samples for robustness. Thresholding each coordinate first makes a classifier learned from a single sample robust for every radius below one, and the source notes that the two models have comparable sample complexity for standard classification.

![[Thresholding makes robust classification of the Bernoulli model need one sample]]

The data models of the theory are much simpler than the image datasets, and the source says so: it calls the gap it proves information theoretic and it postulates that the difficulty of training robust classifiers on images stems at least partially from it. The lower bound is for two specific distributions, the Gaussian mixture and a Bernoulli model on the hypercube, and the paper leaves open whether a separation larger than $\sqrt{d}$ is possible. It is a bound at a perturbation radius of a constant size in a model whose noise variance grows as $\sqrt{d}$, so it says that for a fixed robust accuracy the sample size grows polynomially in the dimension, not that a particular dataset is too small. The source also notes that its lower bound is over class means drawn from the standard normal, so an algorithm that works for the class means of real data by using prior information about them is not excluded.

The trade-off theorem is narrower still. It is about one distribution and about perturbations of radius at least twice the mean of the weakly correlated coordinates, and it is the distribution that makes the trade-off inevitable: the source's point is that a task can be of this kind, not that every task is. Its empirical part is on MNIST, CIFAR-10 and restricted ImageNet, and the source reports that the standard accuracy of adversarially trained networks falls below that of standard ones once the training set is large enough.

Two limits are worth stating. The first is that the CIFAR-10 gap is evidence rather than a test of the theory: the source reports a robust training accuracy far above the robust test accuracy (Section 1.1) and reads that gap as a failure of generalization rather than of fitting, while its sample bounds are for the two model distributions, not for the network. The second is that the theory is for classifiers that are given, or for estimators in closed form; it says nothing about which features a deep network learns, and the trade-off it proves is about a distribution in which the two kinds of feature are put there by hand.

## Relation to other ideas

The [[Law of robustness]] is about a different resource: it bounds the number of parameters that a smooth fit needs, where the results here bound the number of samples that a robust fit needs.

The subject is about the perturbations of [[Adversarial examples]]: the robust error is the error against them, and the question is how a classifier fitted to a sample behaves against them on new inputs. It is also related to [[Distribution shift]], since an adversary that moves each input is a particular, worst-case shift of the test distribution, and the source notes that its Gaussian lower bound transfers to a shift of the mean of the distribution.

The non-robust features of the model with weakly correlated features are the kind of feature that [[Shortcut learning]] describes: predictive on the training distribution and moved by the adversary. The paper does not use that term; its trade-off theorem bounds the robust accuracy of any classifier with a given standard error.

What is open is the size of the gap in models that are not Gaussian, whether a larger separation than $\sqrt{d}$ is possible, and stronger lower bounds, in particular for classifiers that already have high standard accuracy. The source lists these as future directions, together with other perturbation sets and broader classes of distributions, and it says that understanding which properties of a distribution make robust generalization hard or easy is an important direction.
