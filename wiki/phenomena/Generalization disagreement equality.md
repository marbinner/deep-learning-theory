---
type: phenomenon
summary: "The rate at which two independently trained networks disagree on unlabelled data is close to their test error."
home: "[[Phenomena]]"
prerequisites: ["[[Interpolation of the training data]]", "[[Class aggregated calibration error]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Train two networks of the same architecture on the same dataset with two different random seeds, and the rate at which their predictions disagree on unlabelled test data is close to the test error of either network — so the disagreement rate is a label-free estimate of the test error.

**Generalization disagreement equality** is the empirical regularity that [[jiang2022assessing]] named and measured, extending the Agreement Property of [[nakkiran2020distributional]] from pairs trained on disjoint data to pairs trained on the same data: plot the test error of the first run against the disagreement rate of the pair on the test set, and the points fall near the diagonal $y = x$. It matters because the disagreement rate needs no labels: if the equality holds, the test error of a trained network can be read off its agreement with another run without a single test label. The name comes from the equality itself: the generalization error (the test error) equals the disagreement with a second run, in expectation over the runs of the training algorithm. The equality holds across architectures and datasets on near-interpolating networks trained with momentum SGD; on an ensemble of WideResNets under distribution shift the flatness of the gap was measured again by [[kirsch2022note]], and the equality is not unconditional: training on groups of CIFAR-10 sorted by blue intensity breaks it on each group ([[jiang2023joint]]), and the calibration that implies it deteriorates exactly where the equality is interesting ([[kirsch2022note]]).

## The phenomenon

[[nakkiran2020distributional]] measured agreement on classifiers trained on disjoint samples. Their conjecture asks when the pattern extends beyond the pairs they tested.

![[Two networks trained on independent datasets agree with each other about as often as one agrees with the true label]]

![[The agreement property holds for interpolating classifiers]]

[[jiang2022assessing]] extend the observation to the pairs that matter in practice — two runs on the same data differing only in the seed, the data order, or the training subset — and name it the generalization disagreement equality, defined as an expectation over the runs of the algorithm with the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of its runs as the predictor:

![[Generalization disagreement equality of a stochastic learning algorithm]]

On ResNet variants, convolutional networks and fully connected networks trained with momentum SGD on CIFAR-10, CIFAR-100 and SVHN, for four sources of stochasticity — different initialization, different data order, disjoint halves of the training data, and both — the scatter plots of test error against disagreement rate lie close to the diagonal, with $R^2$ and Kendall's $\tau$ generally above $0.85$; the deviation from the diagonal is small and runs against the source's own expectation: the disagreement drops slightly when both models see the same data, where the source expected it to be negligible.

> [!notation]
> - $\tau$ — Kendall's $\tau$, the rank-correlation coefficient between the disagreement rate and the test error across the points of one scatter plot.

![[The disagreement rate of two SGD-trained networks on CIFAR-10 tracks their test error across sources of stochasticity]]

The behaviour persists at high test error: on CIFAR-100 and on a 2000-example subset of CIFAR-10, where the test error reaches $0.5$ to $0.6$, the points still lie near the diagonal, with wider spread. Under distribution shift the picture is less complete: on pairs of ResNet50s trained on one domain of PACS and evaluated on the others, the equality holds approximately for most source-target pairs, with three exceptions among the ImageNet-pre-trained models (its Section 3, Figure 5).

## The smallest model that shows it

For the 1-nearest-neighbour rule, [[nakkiran2020distributional]] bound the gap using only how the inputs are paired. The bound is in Theorem 2 of Appendix G.2.

![[Agreement and accuracy of 1-nearest-neighbour classifiers differ by at most the coupling error]]

[[jiang2022assessing]] give a different explanation for trained networks. If the ensemble of all runs is calibrated, the expected disagreement equals the expected test error. The weaker condition of class-aggregated calibration suffices. When calibration is imperfect, the class aggregated calibration error bounds the gap.

![[The calibration error of an SGD-trained ensemble bounds the gap between its test error and its disagreement]]

![[Class-wise calibration of the ensemble implies the generalization disagreement equality]]

![[Calibration of the ensemble implies the generalization disagreement equality]]

Does agreement with the test error imply that the ensemble is calibrated? The binary example of [[jiang2022assessing]] gives a counterexample.

![[Calibration is not necessary for the generalization disagreement equality]]

The theorems hold for any algorithm and any distribution, but the calibration hypothesis is on the ensemble of all the runs of the algorithm, while the measurement uses a two-model ensemble; the source reports that the two-model ensemble is poorly calibrated even where the equality holds ([[jiang2022assessing]], Table 1: the CACE of the 100-model ensemble on CIFAR-10 with ResNet18 and 10,000 training examples is $0.0437$ against a gap of $0.012$ for AllDiff), which the source takes to suggest that the variance of the disagreement and of the test error over the runs is unusually small, and which it verifies in its Tables 1 and 3 for the variance of the test error.

## Explanations

The theorems of the last section are sufficient conditions, not explanations: they say calibration implies the equality, but calibration itself deteriorates exactly where the equality is interesting, and the source's own measurements do not satisfy its hypothesis.

- **Calibration implies the equality, but the ensembles are not calibrated.** [[kirsch2022note]] reproduce the flatness of the gap on an ensemble of 25 WideResNet-28-10 models trained on CIFAR-10 and evaluated on CIFAR-10 and the shifted CINIC-10, and measure the ECE, the [[Class aggregated calibration error|CACE]] and the class-wise calibration error above increasing thresholds of the predicted error: all three deteriorate as the disagreement grows, in distribution and under the shift, while the gap stays flat. Their conclusion: the empirical regularity is real, but "they are not explained by the proposed calibration metrics".

![[The calibration of an SGD ensemble deteriorates as its disagreement grows]]

- **A feature account reads the equality as a property of the data.** [[jiang2023joint]] develop a closed-form framework for accuracy and agreement of a pair of models on a shared feature distribution, and test it by intervening on the data: sorting CIFAR-10 images into five equally sized groups by the proportion of blue in their total color intensity and training on each group makes the accuracy–agreement difference vary strongly across groups — largest, $0.10$, on the middle group and smallest, $0.05$, on the two bluest — while merging classes into superclasses — which changes the labels but not the features — leaves it unchanged. Since each group is still an i.i.d. dataset, the violation on a group implies the ensemble of its models is not calibrated on it: the authors believe this to be the first direct, non-adversarial construction of natural data on which a deep ensemble is not well calibrated in distribution, from a dataset on which it usually is.

![[Repartitioning CIFAR-10 by blue intensity breaks the generalization disagreement equality on each partition]]

- **A locality account points at 1-nearest-neighbour behaviour.** The source of the Agreement Property considers and rules out two candidate mechanisms on its measurements — the easy/hard decomposition of the test inputs, under which the property would hold pointwise, and pointwise versions of the equality itself — and leaves the mechanism open, its framework pointing to locality ([[nakkiran2020distributional]], Sections 5.2, 5.3 and 4.5).

What would tell the accounts apart is not settled: the theorems say the equality holds whenever the ensemble is calibrated, the measurements say it holds when it is not, and the partition experiment says the equality is sensitive to the feature distribution of the training data.

## How robust is it?

- **Across sources of stochasticity.** The equality holds for initialization, data order, disjoint training halves and their combination, on the architectures and datasets above ([[jiang2022assessing]], Section 3), and the disagreement rate tracks even minute variations in the test error induced by varying hyperparameters such as width, depth and batch size.
- **Across test error.** The behaviour persists where the test error is $0.5$ to $0.6$ (CIFAR-100, and a 2000-example subset of CIFAR-10), where the points still lie in $y = (1 \pm 0.1)x$ for AllDiff and DiffData and in $y = (1 \pm 0.3)x$ for DiffInit and DiffOrder ([[jiang2022assessing]], Section 3).
- **Under distribution shift.** The reproduction on an ensemble of WideResNet-28-10 models holds under the shift to CINIC-10 and on ImageNet and PACS, with the gap flat and the test error growing almost linearly with the disagreement up to a bias ([[kirsch2022note]], Section 5 and Appendix E.2); on the PACS measurements of [[jiang2022assessing]], the equality holds approximately for most source–target pairs, with three exceptions among the ImageNet-pre-trained models.
- **Across partitions of the data.** It is not unconditional: training on the blue-intensity groups of CIFAR-10 breaks it on each group, the difference between accuracy and agreement largest, $0.10$, on the middle group and smallest, $0.05$, on the two bluest ([[jiang2023joint]], Section 6, Table 1).
- **Off-distribution inputs.** The source of the Agreement Property states that the property holds on-distribution and degrades on off-distribution inputs (its Section 2, "Uncertainty and Calibration").

## What is not understood

- **Why it holds.** No mechanism is known for the equality on neural networks. The two accounts above — the feature-distribution framework and the locality of 1-nearest-neighbour behaviour — are both partial: the framework's closed forms are derived from a conceptual model of feature learning and the partition experiment corroborates its prediction, and the locality account is proved only for the 1-nearest-neighbour classifier. The source of the Agreement Property leaves its mechanism open.
- **When the calibration hypothesis holds.** The theorems assume calibration of the ensemble of all the runs, which the measurements reject ([[kirsch2022note]], Section 5) and which the source itself reports as poor for the two-model ensemble ([[jiang2022assessing]], Table 1). No characterization of when calibration of the ensemble holds is known.
- **What the bound buys.** Measuring the [[Class aggregated calibration error]] needs labels on the test distribution, so the bound of [[The calibration error of an SGD-trained ensemble bounds the gap between its test error and its disagreement]] does not by itself give a label-free estimate of the test error; [[kirsch2022note]] call the resulting argument circular, and [[jiang2022assessing]] note the gap as a caveat of their own.
- **Which classifier families satisfy it.** The Agreement Property is a conjecture for the classifier families the source measures ([[nakkiran2020distributional]], Section 6): the property is proved for one rule, and no theorem covers the interpolating networks where it is measured.