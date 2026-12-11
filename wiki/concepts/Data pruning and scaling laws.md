---
type: concept
summary: "Pruning the training data to beat power-law scaling: the theory in the perceptron, the evidence on ResNets, and the limits of score-based selection."
home: "[[Scale and emergence]]"
prerequisites: ["[[Neural scaling laws]]", "[[Replica method]]"]
frameworks: ["[[Statistical mechanics of learning]]"]
models: ["[[Perceptron]]"]
architectures: ["[[Convolutional networks]]"]
status: partial
review: draft
---

> [!claim]
> Pruning the training data can make the test error fall faster than a power law in the number of examples kept, but it needs a score that ranks the examples well and a fraction kept that falls as the initial data grow; at a fixed fraction the power law returns, and at high compression score-based pruning can fall below a random subset.

**Data pruning** is the selection of a subset of the training data before the model is trained. The case for it rests on the weakness of [[Neural scaling laws|neural scaling laws]]: when the test error falls as $R \propto n^{-\alpha}$ with an exponent near 0.1, ten times more examples lower it by only about a fifth. If much of a large dataset repeats information, a smaller, well-chosen subset may carry as much. [[sorscher2022beyond]] give a theory of when a ranking of examples can make the error fall faster than a power law, and observe it on ResNets. [[ayed2023data]] prove that a broad class of rankings cannot keep the coreset faithful in the limit of abundant data, and observe that at high compression three such scores fall below a random subset on CIFAR. This page sets out the theory, the evidence on deep networks, and what the two leave open.

## Intuition

A power law is weak because the examples are drawn without regard to what the model already knows. Each new random example adds less information about the target than the one before, and the information gained per example falls as a power law. [[sorscher2022beyond]] measure this as the rate at which the entropy of the posterior over the model's parameters falls as an example is added (Section 3). A ranking that removes the examples carrying no new information can hold the information gained per example at a positive value, and a positive gain per example makes the test error fall exponentially rather than as a power.

Two things limit the gain, and both are part of the theory.

- **The fraction kept.** A point of the frontier with $n_{\mathrm{prune}}$ retained examples is obtained by pruning a larger initial dataset of $n = n_{\mathrm{prune}}/r$ examples, and the theory chooses the compression level. At a fixed compression level the test error returns to the power law of random pruning with the same exponent, so the gain comes from making the fraction smaller as the initial data grow, not from pruning at a fixed ratio.
- **The quality of the score.** The ranking must agree with the target. If the probe that computes the score is not the teacher, the examples it calls hard lie near the probe's own decision boundary, and below a smallest fraction of the data no further pruning helps. The frontier then crosses back to a power law.

Which examples are the easy ones is not fixed either. The theory says that the best policy changes with the amount of initial data: with little of it, the easy examples carry the coarse information the model needs first, and with much of it, the hard examples carry the fine information that is left.

## The smallest model that shows it

The smallest model in which the effect is computed rather than fitted is the teacher-student [[Perceptron]] of [[sorscher2022beyond]] (Section 3). The inputs are [[Isotropic Gaussian covariates|isotropic Gaussian]], the labels are the sign of a projection on a random teacher's weight vector, and a probe model is trained briefly on the data. Every example is scored by its margin under the probe, the examples with the smallest margins are kept, and a new model is fitted to them as their [[Maximum-margin classifier]]. In the limit of [[Proportional asymptotics|proportional asymptotics]] the test error of the new model has a saddle-point expression computed with the [[Replica method]], and the frontier over the compression level can be read from that expression.

The mechanism is visible in this model. The retained examples are a slice of the data distribution around the probe's decision boundary; how much of that slice is informative about the teacher is set by the overlap between the probe and the teacher. When the probe is the teacher, the slice is the part of the data nearest the true boundary, and the frontier falls at least exponentially.

![[Pareto-optimal data pruning beats power-law scaling in the perceptron]]

The statement contains its own caveat. At a fixed compression level the error only falls exponentially at first, and then returns to the power law with the exponent of random pruning; the exponential frontier is the lower envelope over all compression levels, obtained by pruning more aggressively as the initial dataset grows. The source calls the frontier Pareto optimal for that reason: each point of it is the best error at that number of retained examples, but it is bought with a larger initial dataset.

![[The best pruning strategy changes with the amount of available data]]

The switch between keeping easy and hard examples is a property of the margin ranking, not of a difficulty that is fixed in advance: an example is easy if the probe classifies it with a large margin. The switch is a prediction about which examples to keep, and it can be tested wherever a margin score exists.

![[An imperfect pruning score sets a floor on how far the data can be pruned]]

This last statement is the theory's own account of why the quality of the score matters. At a nonzero angle between the probe and the teacher there is a smallest fraction of the data that can be kept, and it grows with the angle; the angle tends to zero as the probe approaches the teacher, and with it the smallest fraction.

## Formal statement

The objects that the theory and the experiments share are a rule for selecting the subset and a score for ranking the examples. The rule is a [[Data pruning algorithm]]: it takes a dataset and a compression level and returns a subset with that fraction of the examples. [[Score-based pruning algorithm|Score-based pruning algorithms]] are the case in which the choice is fixed by a score function, and they are the ones that both papers study.

![[Data pruning algorithm]]

![[Score-based pruning algorithm]]

A score-based algorithm can be asked to preserve the loss of the full data at every parameter. That is the property of [[Consistency of a pruning algorithm|consistency]], and it is what the negative result of [[ayed2023data]] rules out for rich model classes.

![[Consistency of a pruning algorithm]]

![[No score-based pruning algorithm is consistent for a rich model class]]

The theorem's setting is the abundant-data limit: the number of examples grows without bound, the model class is fixed, and the task is binary classification with a continuous input distribution. The loss is non-negative and vanishes only at the true label. Under these conditions, and for a model class with the [[Universal approximation property|universal approximation property]], every score-based algorithm with an adapted score function has hyper-parameters at which its coreset loss does not converge to the risk on the full distribution.

The conclusion is about consistency and not about accuracy at a finite sample size: the source says that a pruning algorithm can still be valid without being consistent. What the theorem rules out is a guarantee that the coreset represents the data for every model in a rich class as the data grow.

## Evidence and limits

The theory's predictions were tested by training ResNets from scratch on pruned subsets of three datasets. The test error against the number of retained examples was compared with the power law fitted to training on the full dataset.

![[Data pruning beats power-law scaling on ResNets trained on CIFAR-10, SVHN and ImageNet]]

The observation is over the sizes that were run, and the paper says that it would likely see even better scaling with even larger initial datasets, as its theory extrapolates in Figure 1A. It is also a comparison with the power law fitted to the unpruned curve and not with a predicted exponent.

The same paper benchmarked the scores themselves, because the theory makes the gain depend on the quality of the ranking. At ImageNet scale the existing supervised metrics mostly fail to preserve the accuracy of the full dataset at 80 per cent of the data.

![[Few supervised pruning metrics keep ImageNet accuracy at 80 per cent of the data]]

That is the practical difficulty behind the theory: the exponential frontier requires a score close to the true ranking, and at 80 per cent of ImageNet most supervised metrics lose accuracy. The score in that benchmark is compared at 80 per cent and below, not at the aggressive compression levels where the exponential gain is predicted.

The negative side is not a failure of the same experiment but a different limit. [[ayed2023data]] prove that no score-based pruning algorithm with an adapted score function is consistent for a rich model class, and they observe that at compression levels below about 0.3 GraNd and an uncertainty score fall below a random subset, while DeepFool is close to random when the subset is chosen at epoch 1.

![[Score-based pruning is worse than random pruning at high compression]]

The two bodies of evidence are about different settings. [[sorscher2022beyond]] compute a frontier for the teacher-student perceptron with Gaussian inputs and a sign teacher, and observe better-than-power-law scaling on ResNets at the compression levels and dataset sizes that they ran. [[ayed2023data]] work in the limit of many examples with the model class fixed, prove a statement about all score-based algorithms with adapted scores, and observe CIFAR accuracies at compression levels below 0.3. Neither paper runs the other's experiment: one computes a frontier for the perceptron, the other proves an asymptotic statement for any score-based algorithm with an adapted score and runs CIFAR experiments below 0.3.

> [!note] What the two papers do not settle
> The positive results are for the perceptron and for ResNets over the sizes that were run; the negative results are asymptotic in the number of examples with a model class rich enough to approximate any continuous function, and are observed at high compression on two small image datasets. Whether a calibrated score-based algorithm can beat the power law in the regime where the theory predicts it is stated as open by [[ayed2023data]] (Section 5.2), and whether a score with a small enough angle to the target exists at scale is the practical question that the ImageNet benchmark leaves open.

## Relation to other ideas

- [[Neural scaling laws]] and [[Theory of neural scaling laws]] describe the power law that pruning tries to beat; the theory of scaling laws asks where the exponent comes from, and the pruning theory asks whether a subset of the data can carry the information of the whole.
- [[Data-constrained scaling laws]] treats the other way of spending a data budget: repeating epochs over a fixed dataset. Pruning changes which examples are seen, and repetition changes how often.
- [[Curriculum learning]] also orders examples by difficulty, but it keeps all of them and changes the order. The pruning results say which examples to keep when the budget is a number of examples, not the order in which to see them.
- [[Replica method]] and [[Statistical mechanics of learning]] are the tools behind the perceptron calculation. The theory's predictions are asymptotic in the number of examples and in the input dimension, and are not a proof at a finite size.
- [[Overparameterization]] is the regime in which the experiments are run: the networks have more parameters than the retained examples, and the pruning is a choice of which examples the overparameterized model fits.

In the proof, [[ayed2023data]] find a ball around a point at which both labels occur where the score keeps the examples of one label and discards those of the other; a model can be built that is right on the discarded label in that neighbourhood and wrong on the retained one, so the loss on the coreset exceeds the risk (Section 3.3 and Appendix A.3). That is the content of the theorem, and it is why the search for better scores is the part of the subject that is still open.
