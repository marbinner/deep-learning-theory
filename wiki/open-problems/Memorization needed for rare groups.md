---
type: open-problem
summary: "How many individual examples must a learner remember to achieve a prescribed error on rare groups that share some features?"
home: "[[Open problems]]"
prerequisites: ["[[Memorization and the long tail]]", "[[Group robustness]]"]
status: open
review: draft
---

> [!open]
> On data drawn from a long-tailed mixture whose rare groups share some features, how many individual training examples must an algorithm memorize, as a function of the frequency of the rarest group it is to get right, to bring the error on that group within a prescribed level of the optimum?

## The question

No source states this question as a conjecture, so there is no conjecture note to embed. It is the question the hub [[Open problems]] plans under "Memorization and the long tail", next to [[Learning a rare pattern or its examples]] and [[Predicting verbatim recall]]; what the sources give are two theories that each fix part of it and neither reaches. The first theory is the long-tail theory of [[feldman2020does]], which prices, for every algorithm, each training example it does not fit by the frequency prior alone — but in its model subpopulations share no features: they are points of an unstructured domain, or components of a mixture with disjoint supports. The second is the group-robustness literature on rare groups that do share features — the groups of [[Groups given by label and spurious attribute]], combinations of a label with a spurious attribute — which measures the test error of each group but never counts the examples whose memorization the error depends on.

Stated in words, the question fixes neither what the groups share nor which error is prescribed. A precise statement would have to fix at least the following, and no source fixes all of them together:

1. **What the rare groups are and what they share.** A group can be a subpopulation of a mixture, as in the long-tail theory, or the combination of a label with the value of a spurious attribute, as in group robustness. "Share some features" is not stated by either: in the long-tail model the subpopulations have disjoint supports, so what they share is at most the label prior; in the spurious-correlation setting the groups share the inputs of the majority group, so an example of a rare group can be predicted correctly from the majority group's data only if the model learns the feature that decides the label there, not the spurious one. A statement must say which sharing it means and how much of the rare group's label is predictable from the rest of the data. The long-tail theory prices the per-point version of this: $1$ minus the largest probability the labeling prior gives to the label of a point given the rest of the sample (Section 4.2 of [[feldman2020does]]).
2. **What counts as memorizing an example.** The countable quantity the theory has is the [[Label memorization (definition)|label memorization value]] of [[feldman2020does]]: the increase in the probability that the algorithm predicts the observed label of an example when that example is in the training set. A "prescribed error" can be the excess error over the optimum, as in the long-tail theory, or the error of the worst group, as in group robustness; the two give different targets, and no source counts memorized examples per group at either target.
3. **Which learner and which regime.** The long-tail theorems hold for every algorithm and say nothing about what a trained network does; the group-robustness results are about networks trained to convergence or kept from it, and the failure of the worst group under training to convergence is a failure of generalization on training data that is perfectly fit, not of memorization count. A statement must say whether it is about every algorithm in a model, as the theorems are, or about a trained network in a regime, as the measurements are.

## What is known

No result counts the individual examples that must be memorized for a prescribed error on a rare group that shares features with the rest of the data. The known results divide into three groups, each fixing some of the distinctions above and leaving others open.

**The price of an unfitted example, when groups share nothing.** The first group is the long-tail theory of [[feldman2020does]]. In its model the frequencies of the points of an unstructured domain are drawn independently from a prior and the labels come from a prior over labeling functions, so when the labeling prior has high entropy nothing in the rest of the data predicts a point's label, and every algorithm pays for each example it does not fit (Theorem 2.3).

![[Not fitting a training example costs excess error on long-tailed data]]

The coefficient of a singleton is set by how much weight the frequency prior puts on frequencies of the order of $1/n$, so it is of order $1/n$ on a long-tailed prior such as Zipf (Section 2.5), and the paper's memorization-limited algorithms then pay excess error of order one (Section 4.2):

![[The cost of not fitting a singleton is set by the weight of frequencies on the order of one over n]]

With noisy labels the theorem's bound counts only the singletons, each weighted by the confidence margin by which its observed label is the more likely one:

![[Not fitting a noisy singleton example costs its confidence margin]]

These bounds are the closest thing the wiki has to a formula for "how many examples must be memorized", and they answer it only where the groups share no features: each point is its own subpopulation, and the algorithm pays for each unfitted example whether or not its label could be inferred from other examples of the same group. The mixture version of the theory relaxes this with a coupling condition — the algorithm's prediction on a point of a subpopulation is close to its prediction on a fresh point of that subpopulation — but its subpopulations still have disjoint supports and constant labels:

![[A long tail costs an uncoupled algorithm the same excess error]]

What the theory does not price is the case the question asks about: a rare group whose examples share features with examples of other groups, so that one memorized example can decide the predictions on the others, and the cost of not fitting it depends on how much of the group's label the shared features carry. In the mixture version the discount is the coupling strength, which the source says emerges from the interaction between the algorithm and the geometry of the data distribution (Section 3.1).

> [!notation]
> - $c_\ell$ — the coupling strength at multiplicity $\ell$, as in [[A long tail costs an uncoupled algorithm the same excess error]]; this page mentions it to say what the mixture version discounts, not to use it further.

**Rare groups that share features.** The second group is the group-robustness literature, in which the groups share inputs and differ only in whether a spurious correlation holds. The quantity it bounds is the [[Worst-group risk]]:

![[Worst-group risk]]

The setting is the one of [[Groups given by label and spurious attribute]], in which the minority groups are exactly those where the correlation fails. The first measurement is that training to convergence lets both objectives fail on the worst group, because the models fit every group perfectly on the training data:

![[Training to convergence lets both ERM and group DRO fail on the worst group]]

The failure is one of generalization on the worst group, not of a count of memorized examples, and the fixes the source gives are regularization and loss adjustments: keeping the model from the perfect fit, or changing what the loss asks of each group.

![[Strong L2 regularization or early stopping lets group DRO reach high worst-group test accuracy]]

![[Group adjustments to the worst-group risk cut the error on the smallest groups]]

On the theory side, in the convex setting every group DRO solution is an importance-weighted ERM solution, and the equivalence fails without convexity:

![[In the convex setting every group DRO solution is an importance-weighted ERM solution for some weights]]

In the XOR model with a spurious correlation, where the minority group's points are exactly those where the shared feature disagrees with the target, training drives the majority group to full accuracy and the minority group to none:

![[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]]

The theorem is stated in the extreme-correlation regime, where the minority proportion vanishes with the dimension; at constant strength the source simulates that the signal can be learned and leaves the analysis open:

![[The XOR signal can be learned when the spurious correlation is constant, and the spurious feature is not forgotten]]

None of these results counts examples. A model that fails on the worst group fits its training examples — the failure of [[Training to convergence lets both ERM and group DRO fail on the worst group]] is at test time, with near-perfect worst-group training accuracy, which the source attributes to variations in the generalization gaps across groups, and the source says nothing about memorization. On this page's reading, what the group-robustness literature measures is what memorization does not explain: the worst group is fit and still fails. The question asks the reverse: how many of those examples must be fit, and for which error, when the rare group's labels are partly predictable from shared features.

**How fast the tail is learned.** The third group bears on the speed, rather than the count, of learning a rare part of the data. Under heavy-tailed class imbalance, gradient flow makes slow progress on the rare classes in proportion to their frequency, while sign descent is immune:

![[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]]

The result is a theorem about gradient flow and continuous-time sign descent on a stripped-down linear model, and it says how fast the tail is fit, not how many of its examples must be fit for a prescribed error. On the group side, tempering the loss gives each group a margin of its own and changes what the minimum-norm separator does with a spurious feature, but its temperature is tuned per setting rather than derived from a count of examples:

![[Importance tempering extricates minority collapse when the temperature goes on the classifier]]

## What a solution would have to show

No source states the question precisely enough to be settled, so nothing below is a claim of a source; it is what the results above leave for a statement to establish. A solution would have to give one of the following for a named model of shared features, a named frequency law and a named learner:

1. **A memorization-count lower bound that interpolates the two known regimes.** A statement of the form: for this model of groups that share features and this frequency prior, every algorithm whose label memorization on the rare group is below $k$ examples has error on that group at least the prescribed level plus something that vanishes only as $k$ grows — with the long-tail bound recovered when the shared features carry no information about the rare group's labels, and a smaller count when they carry some. The bound of [[Not fitting a training example costs excess error on long-tailed data]] is the disjoint-support end point; what is missing is the discount the shared features produce, the counterpart of the coupling strength $c_\ell$ of [[A long tail costs an uncoupled algorithm the same excess error]] for groups that overlap.
2. **An upper bound, or an algorithm that achieves the prescribed error with few memorized examples.** A construction showing that the count is achievable: an algorithm that memorizes $k$ examples per rare group and predicts the rest from the shared features, with an error bound. The group-robustness fixes are candidates — [[Strong L2 regularization or early stopping lets group DRO reach high worst-group test accuracy]] keeps the worst-group generalization gap small without a count — but none states how many examples its predictor depends on, and the convex equivalence of [[In the convex setting every group DRO solution is an importance-weighted ERM solution for some weights]] does not extend to the non-convex losses of trained networks.
3. **A measurement that separates the count from the fit.** An experiment on a setting with known group structure — the XOR hypercube of [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]] is the smallest on hand — that varies the number of memorized examples of the minority group while holding the rest of the training data fixed, and reads the minority-group test error against that count. The existing measurements vary the regularization or the loss, not the count, and the extraction measurements of [[Learning a rare pattern or its examples]] count memorized examples without tying them to a per-group error.
4. **A statement of what the shared features decide.** Whatever the count is, it must depend on the shared features through one quantity: how much of a rare group's label is predictable from the data of the other groups. The long-tail theory has the per-point version of this — the gap between $1$ and the largest probability the labeling prior gives to a label of a point given the rest of the sample — and a solution would have to measure it per group rather than per point, which no source does. A solution that does not name such a quantity cannot say why two settings with the same group sizes give different counts.

Each of these must name the sharing structure, the frequency law, the learner and the prescribed error, and say whether the answer is about every algorithm in a model or about a trained network in a regime.

## Approaches tried

- **The long-tail theory** ([[feldman2020does]]). A model in which the frequency prior prices every unfitted example: the excess error of every algorithm is a sum over multiplicities of the examples it does not fit, with coefficients computed from the prior. It went as far as exact prices per example, the noisy and privacy extensions, and the mixture version with a coupling condition; it stopped at disjoint supports and constant labels per subpopulation, the case in which the groups share no features, and says nothing about how much of a rare group is predictable from the shared features of the others.
- **Group DRO with regularization** ([[sagawa2020distributionally]]). The worst-group objective on three benchmarks with a ResNet-50 and a BERT, plus strong penalties, early stopping and per-group adjustments. It went as far as worst-group test accuracies above $84\%$ on Waterbirds and CelebA under a strong penalty, where ERM stays near $20$–$40\%$, and group adjustments that cut the error of the smallest groups by more than a third; it stopped at measuring accuracy per group: no statement in it counts the training examples whose memorization the accuracy depends on, and its convex theory does not cover the trained networks its experiments use.
- **Tempering the loss per group** ([[lu2022importance]]). A per-group temperature inside the exponential loss, with bounds on the worst-group error for homogeneous networks under gradient flow and simulations of minority collapse. It went as far as proving that square-root-of-group-size temperatures minimize its bound and that the placement of the temperature decides which groups open; it stopped at a temperature tuned per setting, with no count of examples behind it.
- **The XOR analysis** ([[labonte2026sgd]]). A two-layer ReLU network trained by online minibatch SGD on the XOR hypercube with a spurious correlation: the majority group is driven to full accuracy through the spurious feature and the minority group to none, in the extreme-correlation regime. It went as far as an exact theorem on the two groups the question is about; it stopped at one target function on one distribution, with the constant-strength case left to simulations, and it says what training does to the groups rather than how many examples must be memorized for a prescribed error.
- **The optimization side of imbalance** ([[kunstner2024heavytailed]]). Gradient flow versus sign descent on a linear softmax model with class frequencies spanning orders of magnitude: the loss of a rare class decreases at a rate proportional to the inverse of its frequency under gradient flow and at a frequency-free rate under sign descent. It went as far as separating the two update rules on the mechanism; it stopped at rates of fit, on a model whose samples of a class are all the same vector, and not at a count of examples per group.