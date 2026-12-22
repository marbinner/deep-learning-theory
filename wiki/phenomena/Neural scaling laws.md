---
type: phenomenon
summary: "Test loss falls as a power law in data, parameters and compute over many orders of magnitude."
home:
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
prerequisites: ["[[Bias-variance decomposition]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Random features model]]"]
status: partial
review: draft
---

> [!claim]
> The test loss of a trained network falls as a power law in the number of parameters, the size of the training set and the training compute over many orders of magnitude, and no cited paper proves its value for a language or image model: [[hestness2017deep]] say it is "probably dependent on aspects of the problem domain or data distribution" and that no factor that changes it has been found, while [[henighan2020scaling]] find exponents that differ from modality to modality.

**Neural scaling laws** are the regularities that relate the loss of a trained model to the size of the model, of its training set and of the compute spent on training it. [[hestness2017deep]] reported them in 2017 for machine translation, language modelling, image classification and speech recognition; [[kaplan2020scaling]] made them quantitative for Transformer language models in 2020, fitting a power law in each of the three sizes and then finding one equation that combines the model-size and dataset-size laws. They matter for two reasons. They make the loss at a scale nobody has reached yet predictable from smaller runs, and they turn the question of how to spend a compute budget into a calculation. They are a phenomenon and not an explanation: the curves are measured, and why they have the slopes they do is a separate question, treated on [[Theory of neural scaling laws]].

Classical learning theory makes a different prediction. [[hestness2017deep]] notes that bounds and statistical-mechanics calculations for simple models give exponents of one half, one or two, while the measured exponents settle between about 0.07 and 0.35. Closing that gap is what the explanations below attempt.

## The phenomenon

The observation is a power law in one size at a time.

![[Power-law scaling of the test loss]]

The paper that first characterized the trends across several application domains compared the loss with the size of the training set, in domains where a state-of-the-art model could be retrained on shards of its data. [[hestness2017deep]] did this for four application domains and found a power law in every one.

![[Power-law learning curves across four domains]]

The exponent differs from domain to domain, and within a domain it is shared across architectures but not across metrics: in the word language models of [[hestness2017deep]] an LSTM and a recurrent highway network have the same exponent, and in its speech models a Deep Speech 2 network and an attention model have the same exponent to within the reported uncertainty, while the top-1 error, the top-5 error and the cross-entropy of its image models have exponents 0.309, 0.488 and 0.35. A better architecture moves the curve down; it does not make the curve steeper.

For language models the measurement was made against each of the three sizes separately, and against two of them at once. [[kaplan2020scaling]] trained decoder-only Transformers from 768 to 1.5 billion non-embedding parameters on a corpus of 23 billion tokens.

![[Power-law scaling of the loss with parameters, data and compute]]

The exponents are small, so the improvement per doubling is small: doubling the number of parameters lowers the loss by about five per cent. [[kaplan2020scaling]] say they see no deviation from the trends at the upper end of their range, although the loss must flatten before it reaches zero.

When the model size and the dataset size are varied together, one equation fits both.

![[Joint dependence of the loss on model size and dataset size]]

The equation of [[kaplan2020scaling]] has a consequence that is easy to use: the penalty for overfitting depends on the two sizes mainly through one combination, a power of the model size divided by the dataset size. Growing the model eightfold therefore needs about fivefold more data, not eightfold. Data may grow sublinearly in the model size while the loss stays near its converged value.

The form is not specific to language: [[hestness2017deep]] found it in four application domains, and [[henighan2020scaling]] trained decoder-only Transformers of its own aspect ratios and layer widths on images, video, image–caption pairs and procedurally generated mathematics, and found a power law in each.

![[Power-law scaling across data modalities]]

Two things change from modality to modality: the exponent, and the height of the floor that the loss approaches. [[henighan2020scaling]] reads the floor as an estimate of the entropy of the data and the falling part as an estimate of how far the model still is from the data distribution. Neither reading is a theorem; both rest on the assumption that a large enough model trained on enough data would reproduce the distribution exactly.

## The smallest model that shows it

A model in which the exponent can be computed rather than fitted is linear regression on random features with a teacher–student target, the model of [[bahri2024explaining]] (Section 2.3). The features are drawn at random and held fixed, so the model is linear in its parameters, and the target is a linear combination of a larger pool of features from which the model's features are drawn. With the weights started at zero and the mean squared error, the test loss has a closed form in terms of the eigenvalues of the feature covariance.

![[The kernel spectrum sets the resolution-limited exponent]]

The paper argues that the exponent is the decay exponent of the kernel spectrum, and that in this setting it is the same for the two sizes: the loss as a function of the number of features and the loss as a function of the number of samples have the same slope. The reason is an exact exchange in the linear model. One closed form projects the target onto the features the model has; the other projects it onto the training points it has. Exchanging one projection for the other turns one formula into the other, so growing the features and growing the data do the same thing to the loss ([[bahri2024explaining]], Section 2.4). Sample-wise [[Double descent]] is an instance of the same exchange, for a simple data distribution.

This model also shows where the exponent comes from: [[bahri2024explaining]] trace it to the spectrum of the kernel, which the data distribution and the features together set. For a smooth kernel on a $d$-dimensional manifold the spectrum must decay at least as fast as a rate set by $d$; in the generic case where it saturates this bound, the exponent is proportional to $1/d$. What the model leaves out is feature learning. Its features are fixed, so it describes a network only in the large-width limit, where the network's behaviour is that of a linear model in its random features. Everything that depends on the features changing during training is outside it; see [[Lazy and rich regimes]] and [[Limitations of the kernel regime]].

## Explanations

Five mechanisms are described here. The first two are about one size that grows while the other is held fixed or taken as unlimited. The other three are about what a model has not learned yet. They apply in different settings, and each gives an exponent of its own.

The first is variance, the argument of [[bahri2024explaining]] (Section 2.1). If the trained network's output concentrates around a limit, and the loss is smooth, then the loss also approaches its limit, with a correction of the order of the variance rather than of the standard deviation. The variance falls as one over the number of samples and as one over the width.

![[Variance-limited scaling follows from concentration of the network output]]

This gives an exponent of one without fitting. The resolution-limited exponent is also predicted, but only once the kernel spectrum or the manifold dimension is known. [[bahri2024explaining]] report measuring an exponent of one across architectures, datasets, batch sizes and losses (Section 3.2). The prediction is a statement about the approach to a limit: it describes the loss when one of the two sizes is grown without bound and the other is held fixed.

The second mechanism is resolution, the argument of [[bahri2024explaining]] (Section 2.2). When one size is effectively infinite, the remaining size decides how finely the model can resolve the data. If the data lie on a $d$-dimensional manifold, more data or more parameters let the model pin the target at more points, and the distance from a test point to the nearest pinned point falls as a power of the number of points.

![[Resolution-limited scaling with dataset size]]

![[Resolution-limited scaling with model size]]

The two theorems are bounds, and the exponent they give is $1/d$. The argument is the same in both: the model and the target agree at the pinned points, both are Lipschitz, and the loss is Lipschitz, so the loss at a test point is bounded by the distance to the nearest pinned point. That distance falls as $n^{-1/d}$ for $n$ points on a $d$-dimensional manifold, which is where the exponent comes from. [[bahri2024explaining]] argue that the bound is generically attained, with the exponent multiplied by the order of the first non-vanishing term of the loss's expansion about a pinned point.

The power law holds only while the hierarchy between the two sizes is maintained; [[bahri2024explaining]] report a breakdown of the predicted scaling once the hierarchy is lost (Section 4.1). The theory of [[bahri2024explaining]] does not say what the exponent of natural language should be; it says what sets the exponent when the data have a manifold structure, and it gives the rate rather than the constant.

The third mechanism is learning many things one after another. Suppose that a task has many parts and that each part is learned at a time of its own. The loss is then a sum over the parts that are still missing, and it falls as a power law when the weights of the parts do. This has been proved for a linear softmax classifier with many classes. Each class is learned after a time inversely proportional to its frequency ([[In softmax regression on orthonormal class means a class is learned after a time inverse to its frequency]]), and power-law frequencies give a power law of the loss.

![[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]]

At a small learning rate, [[One-pass SGD follows the power-law cross-entropy curve of gradient flow at a small learning rate|SGD follows the same curve]], so the law also holds in the number of examples. If the classifier sees only a few principal components of the inputs, the loss gains a term that is [[Softmax regression on the leading principal components has a compute-optimal power law|a power of the model size]]. The same picture holds for a target that is a sum of many functions of single directions with power-law weights. There [[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it|the smallest possible error of finding the directions]] is a power law in the number of samples, and [[A two-layer network with a spectral first layer and a ridge readout predicts at the optimal recovery rate|a two-layer network whose first layer is a spectral estimate]] reaches it.

A two-layer network can also learn such a target by SGD alone. For even functions whose expansion in Hermite polynomials starts at degree four or higher, each direction is [[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights|learned in a sudden drop at a time of its own]]. The sum of the drops is a smooth power law, in the number of steps and in the width.

![[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it]]

Quadratic networks do the same under [[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights|gradient flow]] and under [[SGD on orthonormal weight matrices follows the gradient-flow risk curve of a wide quadratic teacher|a form of online SGD that keeps the weight vectors orthonormal]]. There the power law in time is proved for a student of fixed width.

In all these models the power law of the loss comes from a power law that is put into the data.

The fourth mechanism is specific to text: with more data, a language model can use words that are further back. A word at some distance helps only once the training text shows its correlation with the next word above the noise of counting. [[cagnetta2026deriving]] turn this into an exponent that two measured power laws of the text determine.

![[The dataset exponent of a language model is the entropy-decay exponent over twice the correlation-decay exponent]]

The derivation is an argument about scales and not a proof. On two small corpora the predicted exponents agree with the measured ones ([[The dataset exponents of small transformers on TinyStories and WikiText match the prediction from text statistics]]). One of the two power laws is measured with a trained model, so the prediction is not made from the text alone.

The fifth mechanism does not need any power law in the data. If a softmax has to put almost all its weight on one entry, its logits have to grow, and they grow more and more slowly.

![[The loss of a growing softmax falls as the inverse cube root of training time]]

The softmax can be the last layer or an attention head. For checkpoints of Pythia and OLMo-2 models, [[liu2026emergent]] find exponents near one third after subtracting a floor that is fitted for each model ([[The loss of Pythia and OLMo-2 models above a fitted floor falls with an exponent near one third in training time]]).

The last two mechanisms disagree on whether the data set the exponent of a language model. Their tests do not settle it. One fits the loss without a floor against the amount of data, at the end of tuned training, and finds exponents between 0.13 and 0.20. The other fits the loss above a floor against the training time. [[liu2026emergent]] read their exponent as one in the amount of data too, for runs that use every example once, and they object that a fit without a floor ignores the loss that cannot be reduced (Section 5). No cited paper applies both fits to the same runs.

## How robust is it?

The regularity has been reproduced across domains and modalities ([[hestness2017deep]]; [[henighan2020scaling]]), but its quantitative details depend on what is measured.

- **Across domains.** [[hestness2017deep]] finds a power law in all four domains it tests, with exponents between 0.07 and 0.35 except for the top-5 error of its image models, where the exponent is 0.49, and [[henighan2020scaling]] finds one in every modality it tests. The exponent depends on the data distribution: it changes when the input distribution changes, and [[bahri2024explaining]] report that adding noise to the inputs changes it while changing the number of target classes does not (Section 3.3).
- **Across metrics.** Within one domain the exponent depends on the metric. In the image experiments of [[hestness2017deep]] the top-1 error falls with exponent about 0.31 while the top-5 error falls with about 0.49, and the cross-entropy with about 0.35.
- **Across architectures.** A change of architecture or optimizer moves the curve but not its slope, in the four domains of [[hestness2017deep]].

In the domains where the grid of model sizes was fine enough, [[hestness2017deep]] finds that the model which best fits each shard grows sublinearly with the data, with exponents from `0.57` for its image models to `0.92` for its Adam-optimized character language models.

![[Model size grows sublinearly with the training set]]

Two studies fit different allocations of a compute budget. [[kaplan2020scaling]] obtain a model size that grows as the 0.73 power of compute and a number of training tokens that grows as the 0.27 power, and conclude that a growing budget should go mostly into larger models. [[hoffmann2022training]] obtain about 0.50 and 0.50 — 0.50/0.50, 0.49/0.51 and 0.46/0.54 — with three methods and conclude that parameters and tokens should grow in equal proportion, and they say that the fixed learning-rate schedule of the earlier study, which prevents it from modelling the impact of that hyperparameter on the loss, contributes to the conclusion that model size should increase faster than the data size.

![[Compute-optimal allocation of the training budget]]

![[Compute-optimal allocation scales parameters and data equally]]

What is robust is the form and the direction: a power law in each size and a sublinear growth of data with model size. [[kaplan2020scaling]] also find that the number of training steps grows much more slowly than the model size, as the 0.03 power of compute; [[hoffmann2022training]] report the allocation of parameters and data, not a count of steps. The exponents are fits, and the papers say so.

## What is not understood

- **Why the exponents have the values they do.** For the language models of [[kaplan2020scaling]] the measured exponents are 0.076, 0.095 and 0.050, and no cited paper derives these numbers. The prediction from the statistics of the text ([[cagnetta2026deriving]]) has been compared with small models on two other corpora, and it is a heuristic argument. The exponent of one third ([[liu2026emergent]]) is for the loss above a fitted floor, and its derivation is heuristic as well. The resolution-limited theory gives an exponent in terms of the dimension of a data manifold, but the paper says that a precise definition of the manifold is lacking and that its measurements of it are proxies ([[bahri2024explaining]], Section 4.1). The theorems are bounds; the step from bound to exponent is an argument, not a proof.
- **Whether the trends continue.** The loss must flatten before it reaches zero, and no experiment has reached the flattening. [[kaplan2020scaling]] extrapolate the three laws and find that they contradict one another at a scale several orders of magnitude beyond their data: the compute trend passes below the loss that the dataset trend allows, so at least one fit must break down before the crossing. [[henighan2020scaling]] reports the same inconsistency for images and says it does not know how it is resolved. Whether the crossing marks a real limit, as [[kaplan2020scaling]] conjecture, is open.
- **Feature learning.** Most derivations that give an exponent exactly are for models whose features are fixed ([[bahri2024explaining]], [[tsiolis2026sgd]]). For two-layer networks that learn their features by SGD there are now proofs too ([[ren2025emergence]], [[benarous2025learning]]). They hold for Gaussian inputs without any structure, for targets with orthogonal directions and power-law weights, and for units that apply the function of the target itself. In the first paper the input dimension also has to exceed a high power of the number of directions, and in the second the algorithm is not plain SGD. For networks that learn their features by SGD, no cited paper proves an exponent for inputs with a structure of their own, for targets that are not such a sum, or for more layers. For deep networks trained by gradient descent the exponents are measured, or derived by arguments that are not proofs.
- **Capabilities rather than loss.** A smooth decrease in the loss need not come with a qualitative change in what the model can do. [[kaplan2020scaling]] warn that smooth quantitative change can mask qualitative improvements, and [[henighan2020scaling]] find that downstream image classification improves smoothly with the size of the pretrained model. Which abilities follow the loss and which do not is the subject of [[Emergent capabilities]].

## See also

- [[Theory of neural scaling laws]], for the solvable models that derive exponents from the data spectrum.
- [[Double descent]], for the shape of the loss when the model size crosses the number of samples.
- [[Kernel regression learning curves]], for closed-form predictions of the loss from a kernel's spectrum.
- [[Overparameterization]], for why more parameters than samples can help rather than hurt.
