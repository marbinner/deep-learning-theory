---
type: result
summary: For two classifiers trained on two independent train sets drawn from the same distribution, the probability that they agree on a test input is close to the test accuracy of either, on ResNets, kernels and decision trees.
rigor: empirical
provenance: published
source: "[[nakkiran2020distributional]]"
locator: "Section 5.1, Figures 8 and 9"
assumes: ["[[Two independent runs of one stochastic training algorithm]]", "[[CIFAR-10]]", "[[CIFAR-100]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Generalization disagreement equality]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

Two classifiers of the same architecture, trained by the same procedure on two independent train sets drawn from the same distribution, agree with each other on a test input about as often as either one is correct on it: their agreement probability on the test set is close to their test accuracy ([[nakkiran2020distributional]], Conjecture 2, Eq. (12)). The source measures this on ResNet18 with the Myrtle10 kernel on CIFAR-10 and CIFAR-100, varying the number of train samples, on the RBF kernel on Fashion-MNIST, and on decision trees on 92 UCI classification tasks; the property approximately holds for all pairs of identical classifiers, including pairs whose test error is high (its Section 5.1, Figures 8 and 9). The training procedures are standard practice — SGD with standard data augmentation for the ResNets — with no additional hyperparameter tuning.

```quote
In our experiments, we train a pair of classifiers $f_{1},f_{2}$ on random disjoint subsets of the train set for a given distribution. Both classifiers are otherwise trained identically, using the same architecture, number of train-samples $n$, and optimizer. [...] The Agreement Property approximately holds for all pairs of identical classifiers, and continues to hold even for “weak” classifiers (e.g. when $f_{1},f_{2}$ have high test error).
```

## Method

For each setting, the source trains pairs of classifiers on random disjoint subsets of the train set, plots the test error of one against the agreement probability of the pair on the test set, and varies the number of train samples $n$: each point is one pair at one sample size. The agreement probability is estimated on the test set as the fraction of test inputs on which the two classifiers predict the same label, and the test accuracy as the fraction on which one of them is correct; for the UCI tasks, error bars show 95% Clopper-Pearson confidence intervals in estimating population quantities (its Figure 9).

## Remarks

- The two members of a pair differ in the data they were trained on; the source does not study pairs trained on the same data with different seeds. [[jiang2022assessing]] extend the observation to those pairs and name the phenomenon the generalization disagreement equality.
- The claim is a conjecture of the source, not a theorem: it does not specify exactly which classifier families and distributions it holds for (its Section 6). The one proved case is the 1-nearest-neighbour classifier, under a coupling condition ([[The agreement property holds exactly for the 1-nearest-neighbour classifier under a coupling condition]]).
- The equality is an average over the test distribution: it does not hold pointwise, input by input (its Section 5.3).
- The source states that the property holds on-distribution and degrades on off-distribution inputs (its Section 2, "Uncertainty and Calibration").
- The setting the note records names CIFAR-10 and CIFAR-100, where the ResNet18 pairs are measured; the wiki has no page for the other settings of the source — the Myrtle10 kernel, the RBF kernel on Fashion-MNIST and the decision trees on the 92 UCI tasks — so they cannot be named in the setting, and this note's text is the record of them.