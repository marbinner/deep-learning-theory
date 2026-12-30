---
type: result
summary: In experiments on pairs of ResNets, kernel classifiers and decision trees trained on disjoint data, agreement on test inputs was close to test accuracy.
rigor: empirical
provenance: published
source: "[[nakkiran2020distributional]]"
locator: "Section 5.1, Figures 8 and 9, Appendix E.1"
assumes: ["[[Two independent runs of one stochastic training algorithm]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Stochastic gradient descent (definition)]]", "[[Cross-entropy loss]]"]
unreported: [initialization, regime]
shows: ["[[Generalization disagreement equality]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

In the experiments of [[nakkiran2020distributional]], two classifiers trained by the same procedure on disjoint samples agreed on a test input about as often as the first classifier predicted the correct label. Figure 8 compares pairs of ResNet18 classifiers on CIFAR-10 and CIFAR-100, and separately pairs of classifiers using the Myrtle10 kernel on CIFAR-10. Figure 9 compares classifiers using an RBF kernel on Fashion-MNIST and decision trees on 92 UCI classification tasks. The agreement was close to test accuracy even for pairs with high test error.

```quote
In our experiments, we train a pair of classifiers $f_{1},f_{2}$ on random disjoint subsets of the train set for a given distribution. Both classifiers are otherwise trained identically, using the same architecture, number of train-samples $n$, and optimizer. [...] The Agreement Property approximately holds for all pairs of identical classifiers, and continues to hold even for “weak” classifiers (e.g. when $f_{1},f_{2}$ have high test error).
```

## Method

The authors train a pair on two random disjoint subsets of the same size. They measure agreement as the fraction of test inputs on which the predictions coincide, and accuracy as the fraction on which the first classifier is correct. Figures 8 and 9 plot agreement against test accuracy.

The ResNet18 runs use [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[Cross-entropy loss|cross-entropy loss]] with batches of 128. The authors vary the training set size $n$ for the ResNet and kernel experiments. For UCI, each point represents one task, with 40% of the examples for each tree and 20% for testing. The error bars are 95% Clopper-Pearson confidence intervals (Appendix E.1 and Figure 9).

## Remarks

- The two members of a pair differ in the data they were trained on; the source does not study pairs trained on the same data with different seeds. [[jiang2022assessing]] extend the observation to those pairs and name the phenomenon the generalization disagreement equality.
- The general claim is [[The agreement property holds for interpolating classifiers|a conjecture]]. The source proves a bound under a coupling condition for a different classifier ([[Agreement and accuracy of 1-nearest-neighbour classifiers differ by at most the coupling error]]).
- The equality is an average over the test distribution: it does not hold pointwise, input by input (its Section 5.3).
- The source states that the property holds on-distribution and degrades on off-distribution inputs (its Section 2, "Uncertainty and Calibration").
- The dataset, loss and optimizer in the setting table refer to the ResNet18 experiments in Figure 8(a) and (b). The kernel and tree experiments used separate procedures.