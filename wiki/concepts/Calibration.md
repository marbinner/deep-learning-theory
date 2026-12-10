---
type: concept
summary: "Whether the probabilities a classifier reports agree with the frequencies of the outcomes they describe."
home: "[[Generalization]]"
prerequisites: ["[[Supervised learning setup]]", "[[Classification error]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A classifier is calibrated when, for every distribution it reports, the frequency of each outcome among the inputs that receive that distribution equals the probability the classifier gives to that outcome; on CIFAR-100 a deep ResNet is overconfident while a shallower LeNet is much closer to calibrated, and a one-parameter rescaling of the logits lowers the measured error; on CIFAR-10, the binned estimates that measure it can rank the networks differently from their reliability diagrams.

**Calibration** is the agreement between the probabilities a probabilistic classifier reports and the frequencies of what actually happens. A network that assigns probability $0.9$ to a class is calibrated on the inputs with that prediction when about nine in ten of them are of that class. The property is easy to state and hard to measure: a probability is reported for each input, while a frequency is observed only over a group of inputs, so a measure of calibration from finitely many inputs groups them into bins and compares the mean prediction with the observed frequency in each bin, and the choice of bins becomes part of the measurement. The page states the definitions of the property, the weaker condition that the experiments of the sources measure, the quantity that summarises the gap, and what is known about the gap in trained networks and about the post-processing that repairs it.

## Intuition

A classifier that reports a probability is making a promise about a group, not about the single input in front of it. The promise cannot be checked from that input: whether it is right is one bit. It can be checked only by collecting the inputs on which the classifier says the same thing, and comparing the promised probability with the fraction that turns out to be right. The reliability diagram of [[guo2017calibration]] is exactly this check: it plots, for each interval of reported confidence, the accuracy of the predictions in that interval against their mean confidence, and a calibrated classifier puts the points on the diagonal.

Two different promises can be read from a classifier that reports a distribution over the classes. The weaker one is about the class it predicts: among the inputs where it is $90\%$ confident, it should be right $90\%$ of the time. That is [[Confidence calibration]], and it is what the reliability diagrams and the expected calibration error of [[guo2017calibration]] measure. The stronger one is about the whole prediction: the conditional distribution of the label given the predicted distribution should be that distribution, so that the probability the classifier gives to every class, and not only to the one it predicts, is the frequency of that class among the inputs on which it gives it. That is [[Calibration of a probabilistic classifier]], the notion of [[vaicenavicius2019evaluating]].

Calibration is not accuracy. A classifier that ignores its input and reports the marginal frequency of each class is calibrated and uninformative; indeed every function of the input induces a calibrated classifier, as [[Many calibrated classifiers exist]] shows. What calibration adds is a meaning for the probability; it does not by itself make the classifier informative, as the constant classifier shows.

## The smallest model that shows it

The smallest case is binary classification with one score, the probability that the classifier gives to the positive class. Calibration says that among the inputs on which that number takes a given value, the fraction that are positive is that value. The reliability diagram has one point per bin, and the condition is that the points lie on the diagonal. In this case there is no gap between [[Confidence calibration]] and [[Calibration of a probabilistic classifier]]: [[vaicenavicius2019evaluating]] observes that the conditions coincide for two classes, and they separate only when there are at least three.

The first case in which they separate is therefore a classification problem with three classes, and it is small enough to write out. [[Confidence calibration does not imply calibration]] gives six predicted distributions, each occurring with probability $1/6$, whose true conditional distributions are chosen so that the confidence of the predicted class is right on average and every marginal prediction is right on average, while the joint prediction is wrong. What the weaker condition leaves out is the rest of the distribution: a classifier can be right about how often its best guess is right and about the marginal frequency of every class, and still be wrong about the joint distribution of the classes given the prediction.

The opposite extreme is equally small. [[Many calibrated classifiers exist]] says that for any measurable function $h$ of the input, the conditional distribution of the label given $h(X)$ is calibrated. Taking $h$ to be the identity gives the Bayes classifier; taking $h$ to be constant gives the classifier that always reports the marginal distribution of the label, which is calibrated and says nothing about the input. Calibration is thus a property that many classifiers have, and it must be paired with a statement of how informative the classifier is.

## Formal statement

The property that the page is about is the full one, about the distribution the classifier reports and not only its best class.

![[Calibration of a probabilistic classifier]]

The condition that the experiments of the sources measure keeps only the predicted class and its probability. It is the special case of the full condition in which the classifier is read through the predicted class alone.

![[Confidence calibration]]

The calibration of a classifier is captured by the function that says, for each predicted distribution, what the label actually does.

![[Calibration function]]

From the calibration function and a distance between distributions comes the number that the empirical work estimates.

![[Expected miscalibration]]

The quantity is what [[Expected calibration error]] estimates from finitely many predictions by binning them, with the total variation distance between the mean confidence and the accuracy of a bin.

The first general fact about calibration is that it is cheap: every function of the input induces a calibrated classifier.

![[Many calibrated classifiers exist]]

The second is that the weaker condition does not imply the stronger one as soon as there are three classes.

![[Confidence calibration does not imply calibration]]

The empirical measure of the gap can fall short of the quantity it is meant to estimate when the bins are held fixed.

![[Binned estimates of the calibration error are lower bounds]]

That theorem is about the estimator, not about any network. The next statement is an observation about trained networks.

![[A 110-layer ResNet is overconfident on CIFAR-100]]

The repair that the same paper reports is a one-parameter rescaling of the logits, fitted after training.

![[Temperature scaling]]

The rescaling cannot change the predicted class, so it cannot change the accuracy.

![[Temperature scaling leaves the predicted class unchanged]]

On the dataset where the source measures it, the rescaling lowers the expected calibration error below the other post-processing methods compared.

![[Temperature scaling lowers the expected calibration error on CIFAR-100]]

## Evidence and limits

The measurement of calibration from a finite sample is itself approximate, and the approximation has a direction. [[Binned estimates of the calibration error are lower bounds]] shows that with a fixed partition and a convex distance the binned estimate converges to a limit at most the expected miscalibration, so a small measured error is not evidence that the true error is small. [[vaicenavicius2019evaluating]] draws two consequences: with a fixed number of bins and many samples the estimator is asymptotically inconsistent in many situations, with a negative bias, and comparing two models by the realised values of their estimates alone is unjustified, because the estimators are random variables with different distributions. The paper therefore uses consistency resampling, which simulates the distribution of the estimate under the hypothesis that the model is calibrated, and turns it into consistency bars and a p-value test of perfect calibration (Sections 4.2, 4.3 and 4.4). The estimates and the diagrams can also disagree outright about which of two networks is better calibrated:

![[Binned estimates can rank networks differently from reliability diagrams]]

The empirical evidence on deep networks is narrower than the definitions. [[A 110-layer ResNet is overconfident on CIFAR-100]] is a measurement on one dataset with two networks, and it is an observation of the source, not a theorem about deep networks. [[guo2017calibration]] reports the calibration error of its vision and document classifiers before and after post-processing; the numbers are measurements with 15 equal-width bins on the test sets of those experiments, and the source states no bound on the calibration error of any network. The post-processing methods are fitted on a validation set, and the experiments are for a test set that the source assumes is drawn from the same distribution as the training and validation sets (Section 4 of [[guo2017calibration]]).

[[Temperature scaling]] is simple, and its simplicity is also its limit in what it can express: one scalar divides every logit, so the rescaled distribution is the same softmax at a different temperature, and the same temperature is applied to every class and every input. The source finds that this is often enough on its vision tasks, and it reports that a vector scaling solution has nearly constant entries, which it reads as the miscalibration being low dimensional; the same source reports that on CIFAR-10 with a 110-layer ResNet histogram binning reaches a lower error than temperature scaling, so the order of the methods is not the same on every dataset (Table 1 of [[guo2017calibration]]).

The page is about classifiers on a fixed distribution. It says nothing about how calibration behaves under a change of distribution, which is the subject of [[Distribution shift]], and nothing about the calibration of a language model over the facts it generates, which is a different notion with its own definitions on [[Hallucination and calibration]]. What the sources do not provide is a bound: there is no theorem in them that a trained network of a given architecture has calibration error below a stated number, and the empirical findings are measurements on the datasets and architectures named above.

## Relation to other ideas

Calibration is one of the ways a probabilistic model can be good, and it is not the same as a good score. [[vaicenavicius2019evaluating]] argues that expected scores from strictly proper scoring rules do not quantify calibration directly, since a model that is calibrated can be far from the true conditional distribution in expected score, and that different scoring rules can rank the same models differently. The negative log likelihood, which [[guo2017calibration]] measures beside the calibration error, is minimized in expectation if and only if the model recovers the true conditional distribution (Section 2 of the source), while calibration error asks only that the reported probabilities match the frequencies.

The quantity of the page is the [[Expected calibration error]], and the picture of it is the reliability diagram, which plots accuracy against confidence bin by bin. Both are built from an estimate of the [[Calibration function]], and both depend on a partition of the predictions that the analyst chooses.

Calibration is used as a yardstick for methods that model uncertainty. [[Last-layer Laplace approximation matches deep ensembles on calibration]] reports the calibration error of a Bayesian approximation against deep ensembles on image classification, and [[Bayesian deep learning]] is the framework in which those methods sit. The two questions are different: a Bayesian method is a way to produce a distribution, and calibration is one property that the distribution it produces may or may not have.

A third notion appears on [[Hallucination and calibration]], which uses [[Semantic calibration of a language model]]: a calibration of the pieces of information a model generates, not of its class probabilities.

The repair that this page discusses is a post-processing step, and [[Temperature scaling]] is the simplest of the methods that [[guo2017calibration]] compares. The other methods, histogram binning, isotonic regression, Bayesian binning into quantiles and the vector and matrix variants of Platt scaling, trade the single parameter for more flexibility; the source reports that on its vision tasks none of them calibrates better.
