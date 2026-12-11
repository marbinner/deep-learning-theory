---
type: concept
summary: Why independently trained networks disagree usefully, what averaging their predictions does to the error, and what the disagreement says about the solutions training finds.
home: "[[Feature learning]]"
prerequisites: ["[[Bias and variance of a predictor]]", "[[Proper scoring rule]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Averaging the predictions of several independently trained networks lowers the squared error by the ambiguity of the members, the spread of their predictions; in the convolutional networks where it was measured, independent runs reach functions that disagree far more than the checkpoints of a single run.

A **deep ensemble** is a predictor that averages the outputs of several networks, each trained from its own random initialization on the same data ([[fort2019deep]], Section 1; [[lakshminarayanan2017simple]], Section 2.4). The average costs one training run per member, and [[lakshminarayanan2017simple]] propose it as an alternative to approximate Bayesian inference that is simple to implement and readily parallelizable (Abstract). There each member predicts a distribution, the average of the distributions is the prediction, and the spread of the members enters the predicted variance (Section 2.4). The practice raises two questions that the theory treats separately. The first is what averaging does to the error, for any set of predictors, and the answer is an identity for squared loss. The second is where the disagreement between the members comes from in a deep network, and what is measured is that independent initializations reach functions that differ far more than the checkpoints of one training run, which stay largely similar, in the convolutional networks and on the data set where the measurement was made.

## Intuition

Two networks can be wrong in different directions. If one predicts too high and the other too low by the same amount, their average is right, although neither network is. If both are wrong in the same direction, the average is wrong by the same amount as each of them, and averaging buys nothing. What the average removes is therefore not the error of the members but the part of it on which they differ.

The quantity that measures that part is the spread of the members' predictions around their average. The next section defines it and shows the identity, and the identity is exact: at every input, the squared error of the average is the average of the members' squared errors minus their spread.

This is why the diversity of the members is the thing to look at: by the identity, the average is better than the average member only through the ambiguity, and an ensemble whose members all make the same prediction is one member.

![[Ensemble predictor]]

## The smallest model that shows it

Take two members with equal weights, $\alpha_1 = \alpha_2 = 1/2$, and one input $x$ and label $y$. The identity of the next section then reads

$$\bigl( y - \bar f(x) \bigr)^2 = \frac{1}{2} \bigl( y - f_1(x) \bigr)^2 + \frac{1}{2} \bigl( y - f_2(x) \bigr)^2 - \frac{1}{4} \bigl( f_1(x) - f_2(x) \bigr)^2 .$$

The last term is the ambiguity of the two members: the square of their disagreement, divided by four. Take $y = 0$ and let the members predict $f_1(x) = 1$ and $f_2(x) = -1$. Each member has squared error $1$, their average has squared error $0$, and the ambiguity is $1$: the errors cancel exactly. Let both predict $1$ instead. The average has squared error $1$, the ambiguity is $0$, and the average is no better than either member.

The identity does not say that the members should be inaccurate. A member with a small error contributes a small first term, and the ambiguity is subtracted from the average of those terms. It says that among ensembles whose members have the same average error, the one whose members disagree more has the smaller error.

![[Ambiguity of an ensemble]]

## Formal statement

The identity holds for any convex combination of predictors and any input and label; it is not specific to networks, to a data distribution or to a training procedure.

![[Squared error of an ensemble is the average member error minus the ambiguity]]

Two things are worth separating in the statement. The first is that it is an identity and not a bound: for squared loss there is no inequality and no remainder, and the ensemble error is exactly the average member error minus the ambiguity. The second is that it is pointwise. It holds at each input, so it holds after averaging over any distribution of inputs and labels, but it does not by itself say how large the ambiguity is for the predictors a training procedure produces. That is the empirical question of the next section.

[[audhkhasi2013generalized]] extend the decomposition to any loss that is twice differentiable in the prediction, but there, in Theorem 1 of the source, it is an upper bound with a curvature term that does not vanish in general; the exact identity is the squared-loss case (Lemma 2, Eq. (15) of the source).

## Evidence and limits

The identity is about predictors in general. For deep networks, the question is whether independent training runs produce members whose predictions differ, and how much.

![[Independent initializations give more diverse predictions than one training trajectory]]

On CIFAR-10, [[fort2019deep]] report that the final networks from different random initializations are about as dissimilar in their predictions as any two networks, and that their weight vectors are essentially orthogonal, while the checkpoints along one training run stay similar in both (Section 4.1). The source reads this as the explanation for why deep ensembles trained with just random initializations work well (Section 6). It is an observation on the convolutional networks and the data set of the source, and it reports the direction of the effect, not a number.

The average is also used for uncertainty rather than for accuracy, and there the measurement is that the ensemble improves as it grows ([[lakshminarayanan2017simple]]).

![[Increasing the size of a deep ensemble improves its accuracy and uncertainty on ImageNet]]

On ImageNet with an Inception network, the top-1 error falls from 22.166% for one network to 18.675% for ten, and the negative log likelihood and the Brier score fall with the number of networks (Table 5 of the source). The result is a classification experiment: the members are averaged on their predicted probabilities and the training criterion is a [[Proper scoring rule|proper scoring rule]], not the squared loss of the identity. What the table measures is the error and the two scoring rules of the averaged predictor, not the ambiguity of the members.

Two limits of the evidence are worth stating. The identity says nothing about where the ambiguity comes from; it holds for any members, including members that are copies of one another, for which it is zero. And [[fort2019deep]] and [[lakshminarayanan2017simple]] report disagreement and error separately, and neither computes the ambiguity of a deep ensemble or checks the identity on one.

[[garipov2018loss]] collect members differently, at points on a curve between two independently trained networks rather than at checkpoints of one run or at fresh initializations.

![[Networks along a connecting curve make diverse predictions]]

That result measures an ensemble of 50 networks sampled on a curve between two trained ResNet-164 networks, and it reports that the ensemble matches an ensemble of three independently trained networks on CIFAR-100 (Appendix A.6 of the source). It is about points on a curve chosen to connect two solutions, and the two measurements above are about independent initializations and about one trajectory.

The cost is the plain one: a deep ensemble of $M$ members needs $M$ training runs, and one prediction pass per member on a new input at test time. The identity says nothing about the cost.

## Relation to other ideas

The decomposition is the ensemble form of the [[bias and variance of a predictor|bias–variance decomposition]]. The bias–variance decomposition splits the expected squared error of one predictor into a bias, a variance over training samples and the noise; the ambiguity decomposition splits the squared error of an average at one input into the members' average error and their spread. [[audhkhasi2013generalized]] note that the bias–variance decomposition reduces to the ambiguity decomposition when the members have the same functional form and the training sets are drawn from a convex mixture (Section I of the source).

[[lakshminarayanan2017simple]] contrast an ensemble with Bayesian model averaging: the latter performs soft model selection within the hypothesis class, while an ensemble combines the models to obtain a more powerful one (Section 1). The [[Bayesian deep learning|Bayesian]] predictive averages the function over a posterior distribution over the parameters, while a deep ensemble averages the functions that several training runs reached. The two averages are over different objects, and the identity above is about the second.

What the disagreement says about the solutions that training finds is the other half of the subject. Independent runs reach functions that are about as dissimilar as any pair, while the checkpoints of one run stay together. [[Mode connectivity]] records that the solutions themselves are not isolated: two independently trained networks are joined by a curve of nearly constant loss ([[garipov2018loss]]). The two facts are about different things, the functions in prediction space and the parameter vectors in weight space, and the sources of each measure them separately.

The hub that plans this page asks why independently trained networks disagree usefully. The identity answers what the disagreement is worth at one input; the measurements answer that independent initializations produce it. What the statements here do not answer is why the training procedure reaches several solutions at all; that is the subject of the [[Loss landscape]] and of [[Implicit bias of gradient descent]].

Whether the ambiguity of a deep ensemble can be predicted from its architecture, its data or its training procedure is open, and this page states no result about it.