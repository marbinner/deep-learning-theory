---
type: open-problem
summary: "How much of the gain from averaging predictions across independently trained models can be recovered by sampling weights near a single solution?"
home: "[[Open problems]]"
prerequisites: ["[[Deep ensembles]]", "[[Mode connectivity]]"]
status: open
review: draft
---

> [!open]
> For a trained solution and the [[Ensemble predictor|ensemble]] of independently trained solutions, how much of the gain the ensemble makes over the single solution — in error, uncertainty or calibration — can a distribution over weights concentrated near the single solution reproduce, and under what conditions does it recover all of it?

## The question

A [[Deep ensembles|deep ensemble]] averages the predictions of several networks, each trained from its own initialization, and that average is better than the average member: on ImageNet, adding members lowers both the classification error and the negative log likelihood ([[lakshminarayanan2017simple]], Section 3.4 and Table 5), and by the ambiguity decomposition the average is better than the average member exactly by the spread of the members around the ensemble's prediction, which the identity calls the ensemble's ambiguity ([[Squared error of an ensemble is the average member error minus the ambiguity]]). The question this page asks is where that spread comes from, and how far it can be replaced. Some of the procedures that sample weights near a trained solution produce a distribution over weights from one training run: a subspace and a Laplace approximation are built around one solution, and the page's own last section says a connecting curve needs two training runs to find its endpoints. Can such a distribution reproduce the ensemble's gain?

No paper states this question as a conjecture, so this page states no conjecture of its own for it. What is missing for a precise statement is a quantity to compare. The ensemble's gain is measured against the single solution it averages: the ambiguity of the [[Ensemble predictor|ensemble]], which the decomposition turns into the difference between the ensemble's error and its members' average error. A distribution $\pi$ over weights near a solution $\theta_0$ recovers the gain of an $M$-member ensemble if the predictor that averages $f(x;\theta)$ over $\pi$ reaches the same error, or the same expected calibration error under distribution shift, as the ensemble, with the same members' accuracy. The measurements below compare procedures on the same axis — the diversity–accuracy plane of [[fort2019deep]] — but none of them states the recovered fraction as a quantity, and none gives a condition under which a local distribution recovers all of it. The question as this page states it is the page's own framing; no source states it as a theorem or a conjecture.

## What is known

What is known is a set of measurements on convolutional networks, and one proved identity that says what the ensemble's gain is made of. The page's table groups the measurements by the model system and architecture they hold for; all of them are on the datasets of their source, with the optimizers its source used.

**The gain of averaging is the ambiguity of the members.** The identity that separates the two is exact for squared loss and pointwise in the input:

![[Squared error of an ensemble is the average member error minus the ambiguity]]

It says that among ensembles whose members have the same average error, the one whose members have the larger ambiguity has the smaller error. It does not say how large the ambiguity of an ensemble trained by gradient descent is, nor whether a distribution over weights near one solution can produce it.

**Independent initializations disagree; a single run does not.** On CIFAR-10, the final networks from different random initializations disagree on far more test points than the checkpoints of one training run; the weight vectors of two different initializations are essentially orthogonal, while their predictions are about as dissimilar as any other pair (Section 4.1, Figure 3):

![[Independent initializations give more diverse predictions than one training trajectory]]

**Sampling near one solution stays near it.** The four subspace methods of [[fort2019deep]] — random subspace, dropout, a diagonal Gaussian and a low-rank Gaussian, each built around one trained solution — sample functions that stay in the prediction-space neighbourhood of that solution, and in the t-SNE plot of Figure 4 they do not overlap the functions of another randomly initialized run:

![[Subspace sampling around one solution does not leave its prediction-space neighbourhood]]

**The trade-off is worse for subspace sampling.** In the diversity–accuracy plane, the solutions of independent initializations trade accuracy for prediction diversity better than the subspace samples on every dataset and architecture the source shows, and the separation grows with the difficulty of the task and the power of the network:

![[Independent initializations achieve a better diversity-accuracy trade-off than subspace sampling]]

**The two are complementary.** Ensembling and subspace sampling give complementary benefits, and the relative benefits of ensembling are higher as it averages predictions over more diverse solutions:

![[Ensembling and subspace sampling give complementary benefits]]

The same source measures that cyclic stochastic gradient MCMC, which is designed to explore several modes, produces a statistically significantly less diverse set of functions than independently initialized ensembles on CIFAR-10 and CIFAR-100 with a ResNet-18, over 4 experiments each with mean and $1\sigma$ intervals, and attributes the gap to the shared initialization of its runs (Appendix C, Figure S5).

**A curve between two solutions passes through diverse functions.** The measurements above are about distributions built around one solution. A connecting curve between two independently trained solutions is a different object: an ensemble of 50 networks sampled on a one-bend polygonal chain between two ResNet-164 networks matches an ensemble of three independently trained networks on CIFAR-100, which says the points on the curve are not copies of the endpoints:

![[Networks along a connecting curve make diverse predictions]]

The [[Mode connectivity|mode connectivity]] literature this belongs to reports that the low-loss region is connected but its functions change along the curve, and the source of the curve result reads this as the curves passing through diverse networks. It does not measure how much of the ensemble's gain a curve recovers, and the FGE runs of the same source collect their networks from short learning-rate cycles run on one trained network, starting from its trained weights, where the disagreement between two of them is lower than between two independently trained networks (14.57% against 19.97% on CIFAR-100, Section 6).

**A local posterior approximates the ensemble for calibration, not for diversity.** The two last-layer Laplace variants of the source — the default post-hoc Kronecker-factored one, and the last-layer variant with a full empirical Fisher Hessian and the probit predictive — are competitive with a deep ensemble of five networks on calibration under distribution shift on MNIST and CIFAR-10, at a negligible overhead over the cost of the maximum a posteriori network they are fitted to, against two to five times that cost for the deep ensemble:

![[Last-layer Laplace approximation matches deep ensembles on calibration]]

The measurement is of calibration — the expected calibration error and the negative log likelihood — and not of the ambiguity of the members or of the disagreement of their predictions; it says the local approximation can match the ensemble's uncertainty quality, not that it reproduces the functions the ensemble averages over.

Two measurements put bounds on what any such comparison can claim. First, the source of the diversity–accuracy plane derives idealized upper and lower limits of the curve and reports that even the independently initialized solutions do not reach the upper limit, the one where predictions are uncorrelated with the reference solution's (Appendix D). Second, the straight line between the minima of two copies of the same randomly initialized network trained with different SGD noise reaches random guessing at initialization on standard ResNets and VGG networks, while copies forked after a few thousand steps are linearly connected ([[Networks trained from different initializations are not linearly connected]], [[frankle2020linear]], Section 3). What that says about the shape of the region a local distribution over weights near one trained solution explores is a question no source measures.

## What a solution would have to show

A solution would have to state, and either prove or measure, how much of the ensemble's gain a distribution over weights near one solution recovers, and what makes it recover all of it. Three things are missing, each named by what the results above leave out.

First, a quantity. The ambiguity decomposition makes the ensemble's gain the ambiguity of its members, but no source states the recovered fraction — the ambiguity of a local distribution over weights, compared with the ambiguity of an ensemble of the same size — nor proves a bound on it. The measurements of [[fort2019deep]] compare the two families of procedures on the diversity–accuracy plane and report that the plane's upper limit is not reached by either; they do not compute the ambiguity of an ensemble or check the identity on one, and they do not state what fraction of the ensemble's gain a subspace distribution recovers.

Second, a condition. The measurements say that on the networks and datasets they ran, subspace sampling around one solution stays in that solution's neighbourhood and trades accuracy for diversity worse than independent initializations, and that the separation grows with the difficulty of the task. What is missing is a statement of when the opposite happens: a condition on the loss landscape, the training procedure or the distribution over weights under which a local distribution reaches the same spread of predictions as an ensemble. [[garipov2018loss]] shows that curves between two solutions pass through diverse functions, and the low-loss-tunnel measurement of [[fort2019deep]] (Appendix A, Figure S3) confirms that the functions along a tunnel remain distinct, as [[garipov2018loss]] reports; neither says what property of the landscape makes a local distribution diverse enough to stand in for an ensemble.

Third, a measurement on the ensemble's own terms. The Laplace result shows that a local posterior can match an ensemble's calibration at a negligible overhead over the cost of the maximum a posteriori network it is fitted to; the diversity–accuracy results show that subspace sampling does not match an ensemble's diversity. What is missing is the comparison on the quantity the decomposition names: the error of the ensemble against the error of the predictor that averages the posterior, on the same data and the same network, with the members' accuracy held fixed. No source computes both sides.

## Approaches tried

**Subspace sampling around one solution.** [[fort2019deep]] build four subspaces around one trained solution — random directions, dropout, a diagonal Gaussian from the statistics of recent training iterations, and a low-rank Gaussian from their principal components — and measure the functions they sample. The samples stay in the prediction-space neighbourhood of the solution they were built around (Section 4.2, Figure 4), and in the diversity–accuracy plane the family trades accuracy for diversity worse than independently initialized solutions on CIFAR-10, CIFAR-100 and ImageNet (Section 4.3, Figures 6 and 7). The approach stopped at the measurement: the source does not state what would make a subspace reach further, and it lists methods that achieve higher diversity than deep ensembles as a direction for future research (Section 6).

**Ensembling, with and without subspace sampling.** The same source compares four predictors as the ensemble size grows — the single solution, subspace averaging, the ensemble, and the ensemble with subspace sampling inside each member — and reports that subspace sampling and ensembling provide complementary benefits and that the relative benefits of ensembling are higher over more diverse solutions (Section 5); in the plot of Figure 8 the fourth predictor appears lowest in error across the ensemble sizes compared — a reading of the plot, since the source states the two hypotheses above and not this ordering. This is the closest existing answer to the question: subspace sampling adds something to an ensemble, but it does not replace the independent initializations. The comparison is on CIFAR-10 and CIFAR-10-C with a MediumCNN and on ImageNet with a ResNet50v2, and the source rejects subspace samples whose validation accuracy is below $0.65$ to keep the comparison fair.

**Sampling a low-loss curve between two solutions.** [[garipov2018loss]] connect two independently trained ResNet-164 networks by a one-bend polygonal chain and ensemble the networks at 50 points on it; the ensemble matches an ensemble of three independently trained networks on CIFAR-100 (Appendix A.6), and after temperature scaling it beats it. The approach shows that the region between two solutions holds diverse functions, but it needs two training runs to find the curve, and the FGE variant that collects its networks from short learning-rate cycles run on one trained network, starting from its trained weights, reports lower disagreement between its members than between independently trained networks (Section 6). The wiki's pages on [[Mode connectivity]] and [[Linear mode connectivity]] describe the geometry this approach rests on.

**A local posterior.** [[daxberger2021laplace]] benchmark the two last-layer Laplace variants of the source — the default post-hoc Kronecker-factored one and the last-layer variant with a full empirical Fisher Hessian and the probit predictive — against a deep ensemble of five networks on MNIST and CIFAR-10, and find the variants competitive with the ensemble on calibration under distribution shift, at a negligible overhead over the cost of the maximum a posteriori network they are fitted to (Section 4.2). The approach reaches the ensemble's calibration quality with one training run, but the measurement is of calibration and not of the ambiguity of the members, and the source's own comparison does not compute the ensemble's ambiguity or the posterior's.