---
type: result
aliases: [Szegedy et al. 2014 report that adversarial examples transfer across models and training sets]
summary: Adversarial examples generated for one network misclassify networks trained from scratch with different hyperparameters and, to a smaller extent, networks trained on a disjoint subset of the MNIST training data.
rigor: empirical
provenance: published
source: "[[szegedy2014intriguing]]"
locator: "Section 4.2, Tables 2 and 4"
assumes: ["[[Inputs in the unit box]]"]
unreported: [target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

Adversarial examples constructed for one MNIST classifier misclassify other classifiers trained from scratch. On the six classifiers of [[Close adversarial examples exist for every model of every network studied]], the examples built for one are fed to the others: a fraction between 6.6% and 48.1% of them are misclassified by a network with different hyperparameters — different weight decay, different number of hidden units, or a different architecture family (Table 2 of the source), against 2%–10.1% for Gaussian noise of comparable size. When the training set itself is split in two and networks are trained on the halves, the examples built for a network trained on one half are still misclassified by networks trained on the other half, at rates of 5.1%–8.2% at the original distortion and 22%–98% when the distortion is amplified to a standard deviation of $0.1$ (Table 4 of the source). The source reads this as evidence that adversarial examples are not an artifact of overfitting to one model or one training set.

```quote
Cross model generalization: a relatively large fraction of examples will be misclassified by networks trained from scratch with different hyper-parameters (number of layers, regularization or initial weights). [...] Cross training-set generalization a relatively large fraction of examples will be misclassified by networks trained from scratch on a disjoint training set. [...] The above observations suggest that adversarial examples are somewhat universal and not just the results of overfitting to a particular model or to the specific selection of the training set.
```

## Method

The six classifiers of Table 1 of the source are trained on the full MNIST training set with L-BFGS until convergence; the examples distorted for one model are fed to each of the others, and the error rate of each is the fraction misclassified (Table 2). For the training-set split, the 60,000 MNIST training images are divided into two halves of 30,000 each, and three sigmoid networks are trained: two of them (FC100-100-10 and FC123-456-10) on the first half, and the third (FC100-100-10) on the second. The distorted test examples are fed to each model (Table 4); the same table reports Gaussian noise of matched standard deviation as a control. The distortion is the $\ell_2$ norm on the $[0,1]$ pixel scale.

## Remarks

- The rates are what the tables report; the source itself describes them as "a relatively large fraction" and does not test the transfer against a null hypothesis beyond the noise controls. The noise controls in Table 2 misclassify at up to 18.3% for the heavily regularized softmax, so the transfer is above the control but not total.
- The cross-training-set result is on non-convolutional sigmoid networks on MNIST only; the source does not report it for convolutional networks or other data sets.
- [[goodfellow2015explaining]] gives the explanation the source asks for: networks trained on the same task learn similar classification weights, so their adversarial directions align.
