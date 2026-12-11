---
type: concept
summary: "Large-scale tests of which proposed complexity measures actually predict generalization."
home: "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> When dozens of proposed complexity measures are ranked against the generalization gap of thousands of trained convolutional networks, sharpness and gradient noise track it on average, norm-based bounds can move opposite to it, and under a worst-case test over changes of one hyperparameter every measure fails in some environment.

**Empirical evaluation of generalization measures** is the work of testing, on large families of trained networks, whether the quantities that generalization theory proposes actually track the [[Generalization gap (definition)|generalization gap]]. A generalization measure is a quantity computed on a trained network that is meant to be larger when the gap is larger, without being computed on held-out data. Generalization bounds supply such quantities from theory: the norm of the weights, a product of spectral norms, a PAC-Bayes divergence. Others come from observation: the sharpness of a minimum, the variance of the gradient. Each is a claim that the quantity orders networks as their gaps do, and the studies that answer it train large families of networks and compare the ordering each measure gives with the ordering of the true gaps. The question matters because a bound that does not track the gap cannot explain why the networks generalize, and because a measure that does track it could be used to select models without a validation set.

The two studies this page rests on are [[jiang2020fantastic]], which trains more than 10,000 convolutional networks on CIFAR-10 and SVHN and computes more than 40 measures on them, and [[dziugaite2020search]], which re-evaluates 24 measures derived from a subset of the first study's measures on 10,000 further runs under a worst-case criterion. Both report that the spectral and many other norm-based measures do poorly, and that the PAC-Bayes flatness measures and the path norm do better on average. The first study also finds its sharpness-based measures, and a measure computed from the optimization run, to be predictive; the second adds that under a worst-case test every measure fails in some environment.

## Intuition

A measure can be wrong in two ways. It can be uncorrelated with the gap, which is easy to detect. Or it can be correlated with it for a reason that has nothing to do with the network's capacity to generalize: a hyperparameter that is varied in the experiment can drive both the measure and the gap, and then the measure predicts the gap without explaining it. [[jiang2020fantastic]] states this pitfall for a study that varies one or two hyperparameters, or that trains on different fractions of random labels: the hyperparameter is the common cause of both quantities, and the measure itself has no causal relationship with generalization (Section 2).

The design that both studies adopt is meant to expose this. A family of networks is trained over a grid of hyperparameters, and a measure is judged by how often it orders two networks the same way the gap does. Because all the hyperparameters are varied together, a measure that captures only one of them is caught: within a group of networks that differ in one hyperparameter only, a measure that ignores that hyperparameter returns the same value for every member, and so it ranks nothing. The two studies then differ in how they combine the groups. [[jiang2020fantastic]] averages the correlation over the groups; [[dziugaite2020search]] takes the worst group, on the argument that a theory of generalization is as strong as its weakest part, and that averaging over environments can hide a failure in one of them (Sections 1.1 and 7).

A second design choice is common to both and needed for the comparison to mean anything: training stops when the average cross-entropy loss reaches a fixed small value, rather than after a fixed number of epochs. If models were stopped after a fixed number of steps, a faster optimizer would fit the training data more, and the training loss itself would predict the gap, so every measure that correlates with training loss would look good for a reason that has nothing to do with complexity ([[jiang2020fantastic]], Appendix A.2; [[Training stops at a fixed cross-entropy]]).

## The smallest model that shows it

The smallest form of the experiment is a pair of networks. Train two networks with the same architecture, data and optimizer, and let them differ in one hyperparameter: the depth, the width, the learning rate, the training-set size or the dataset. Compute the measure on both and the true gap on both, and ask whether the measure orders them in the same direction as the gap. One such pair carries almost no information; a family of pairs, over many values of the differing hyperparameter and many values of the others, carries the evidence.

This minimal design also shows what a measure has to do to pass. Let the measure be the depth of the network, and consider two pairs. In a pair where the depth changes, the deeper network has the larger or smaller measure, and the pair is predicted correctly whenever the deeper network also has the larger gap. In a pair where both networks have the same depth and the learning rate changes, the measure is equal for the two networks: it cannot order them, and the pair is a tie. A study that averages over all pairs and all hyperparameter axes therefore gives a depth-only measure credit for the depth axis and nothing for the others. This is the thought experiment with which [[jiang2020fantastic]] introduces its granulated coefficient: the paper reports that in its own pool such a measure would reach an overall rank correlation of $0.362$ but a granulated coefficient of only $0.11$ (Section 2.2.2). The smallest model of the phenomenon is therefore not one network but a pair of networks that differ in one thing, and a measure that cannot say which of the two has the larger gap.

The worst-case version is just as small. For one pair, the sign-error of a measure is $0$ if it orders the two networks as the gap does, $1$ if it orders them the other way, and $1/2$ if it cannot order them; the robust sign-error is the maximum, over the environments, of the average sign-error within an environment. A measure that passes a family of environments has a low maximum, not merely a low average ([[dziugaite2020search]], Section 5).

## Formal statement

Both studies evaluate the same kind of object, which the wiki states as its own note.

![[Generalization measure]]

The first study trains 2,187 networks from a grid of seven hyperparameters on CIFAR-10, computes more than 40 measures on each, and reports Kendall's rank correlation between each measure and the generalization gap, together with a granulated coefficient that averages the correlation within each hyperparameter axis. Its most striking result is that a norm-based bound moves opposite to the gap.

![[The spectral norm bound anti-correlates with the generalization gap]]

The same study finds that the measures built on sharpness do better than any of the norm-based families it tests, and that a single number — the inverse of the largest magnitude-aware perturbation that keeps the perturbed training error at most $0.1$ — is the best of the families it compares.

![[Sharpness-based generalization measures rank the gap best in a large-scale study]]

It also finds that quantities computed from the optimization run can be predictive: the number of iterations in the initial phase is negatively correlated with the gap, and the variance of the per-example gradients at the end of training is positively correlated within every hyperparameter axis.

![[Gradient noise at the end of training predicts the generalization gap]]

The second study collects 10,000 runs over a grid of five hyperparameters on CIFAR-10 and SVHN, adapts 24 of the same measures, and evaluates each on 1,600,000 pairs of runs that differ in one hyperparameter. It judges a measure by the worst sign-error over the environments the grid produces. Its headline result is that every measure fails somewhere.

![[No generalization measure is robust across every hyperparameter change]]

The failures are not uniform across the kinds of change, and the study breaks the environments down by which hyperparameter is varied. Most measures survive changes of the training-set size, none survives changes of width or depth everywhere, and the norm-based measures do best under changes of the learning rate.

![[Generalization measures survive some hyperparameter changes and not others]]

A measure can fail to order every pair correctly and still carry information about the value of the gap. The same study fits an affine function of each measure to the numerical gap and compares its worst-case error over the environments with a constant predictor, and reports that many measures do better than the constant.

![[Generalization measures predict the numerical gap better than a constant]]

## Evidence and limits

The evidence is a large number of trained networks and a small number of datasets. [[jiang2020fantastic]] trains 2,187 models on CIFAR-10, repeats the grid five times, and repeats it once on SVHN, for more than 10,000 networks; the paper says its architectures are relatively small and do not reflect production models, and that it studies only classification with convolutional networks on two image datasets (Section 5). [[dziugaite2020search]] trains 10,000 runs of a fully convolutional Network-in-Network on CIFAR-10 and SVHN, with five hyperparameters and ten seeds per setting (Appendix C). Neither study includes a residual network, a transformer, or a language task. The measures are also a selection: the second study modifies a subset of the first study's measures to normalize them by the square root of the dataset size, so its numbers are not the same measures under a new name (Appendix C.6).

The two studies do not give the same numbers, and [[dziugaite2020search]] says why. Its analysis combines the two datasets, filters pairs whose gap difference is below the Monte Carlo noise, and uses hyperparameter ranges different from the first study's; most of the first study's models use dropout, while its own do not. It reports that on CIFAR-10 no measure has an average-case performance much better than a coin flip on the depth environments, while [[jiang2020fantastic]] finds measures that do well there. It also reports general findings that persist across the two: the good average-case performance of the path norm and the PAC-Bayes flatness measures, and the poor performance of the spectral measures (Section 6). Since both papers state these comparisons, the page reports them and draws no further conclusion from them.

The most important limit is that all of this is correlational. [[jiang2020fantastic]] says that a correlation can be produced by a hyperparameter that causes both quantities, and offers its granulated coefficient and a conditional-independence test as only a small step towards the causal question (Sections 2.2.2 and 2.2.3). [[dziugaite2020search]] says explicitly that it neither claims nor seeks to identify causal relationships, and that its method evaluates a measure as a predictor under interventions on hyperparameters (Sections 2 and 7, Appendix E). Neither study perturbs the trained parameters to test whether changing the measure alone changes the gap: the first judges measures by correlation and the second by prediction under changes of hyperparameters ([[jiang2020fantastic]], Section 2; [[dziugaite2020search]], Section 4).

The choice of stopping criterion is part of what is measured. Both studies stop at a training cross-entropy of $0.01$; [[jiang2020fantastic]] reports that a stopping rule based on the number of epochs would let the training loss predict the gap, and states that the choice of stopping criterion could completely change the evaluation and the resulting conclusions (Appendix A.2). The results are also about the particular grid: [[dziugaite2020search]] reports that of 4,000 width environments only 328 remain after pairs with no measurable difference in gap are discarded, because the networks at those widths are all overparameterized and their gaps barely change (Section 6).

## Relation to other ideas

The measures that the studies test are the quantities of the classical theory. Norm-based bounds, the product of spectral norms in particular, are the subject of [[Norm-based generalization bounds]] and [[Uniform convergence]]; the finding that the spectral bound moves opposite to the gap bears on that programme, though the studies test the measure as a predictor and not the bound as a theorem. [[Margin theory]] supplies the margin that enters several of the measures, and [[PAC-Bayes bounds]] supply several of the sharpness-based measures, the family that does best in [[jiang2020fantastic]].

The sharpness family connects to [[Sharpness]] and the hypothesis of [[Flat minima]]. The gradient-noise measure is read by [[jiang2020fantastic]] as a kind of flatness of the minimum reached at the end of training, and the paper reports that a larger stable learning rate, which implies smaller minibatch-gradient noise, is the connection it offers (Section 4.4). The measurement of a trained network's complexity also bears on [[Algorithmic stability]], [[Compression bounds]] and [[Information-theoretic generalization bounds]], whose quantities are of the same kind but are not among the measures the two studies evaluate.

The methodological disagreement between the two studies is itself part of the subject. [[jiang2020fantastic]] averages a rank correlation over hyperparameter axes and adds a conditional-independence test; [[dziugaite2020search]] replaces the average by a worst case, on the argument that averaging can hide a failure that a theory has to explain. The second paper's positive proposal is that measures should be evaluated within the framework of distributional robustness, over a family of environments, and that the failures it finds are the beginning of the evaluation rather than its end (Sections 1 and 7). What the two studies leave open is a measure that is robust across every environment in such a family, and neither study reports one; the second paper says that future work could build on its robust regression methodology to formulate new measures (Section 7).

The studies also bear on how a measure may be used. A measure that fails to order every pair can still predict the numerical value of the gap better than a constant, which is what [[Generalization measures predict the numerical gap better than a constant]] reports, and [[dziugaite2020search]] says that measures which do well in that task could be used for model selection, though they would not necessarily be useful in a bound (Section 4.2). That distinction — a predictor of the gap against a bound on it — is the one the page's results keep returning to.