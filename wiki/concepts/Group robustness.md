---
type: concept
summary: "Learning a classifier whose error on every pre-defined group of the data is small, when a feature predicts the label on most of the training data only."
home: "[[Generalization]]"
prerequisites: ["[[Empirical risk minimization]]", "[[Overparameterization]]"]
frameworks: []
models: ["[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> When a spurious feature predicts the label on most of the training data, a model trained to convergence fits every group perfectly on the training data and fails on the worst group at test time, under both average-loss and worst-group training; worst-group accuracy returns when training is kept from the perfect fit — by a penalty strong enough to prevent it, by early stopping, or by a per-group change of the loss — because then the worst-group generalization gap is small and the training trade-off between groups decides the test error.

**Group robustness** is the problem of a classifier that does well on every group of the data distribution, not only on average, when the groups differ in size because a spurious feature correlates the label with one of them on most of the training data. The objective is the [[Group distributionally robust optimization objective|group DRO objective]] — the worst-case expected loss over all mixtures of the groups, equal to the [[Worst-group risk]] — which [[sagawa2020distributionally]] adopt from prior work on group DRO (its Section 2, citing Hu et al. 2018 and Oren et al. 2019): the training distribution is a mixture of known groups, and the benchmarks are Waterbirds, CelebA and MultiNLI, where a feature (background, gender, negation words) predicts the label on most of the training data — on Waterbirds, $95\%$ of each label is placed against its correlated background. The first evidence on overparameterized models is theirs too. Two later papers attack the same failure from different sides: [[lu2022importance]] changes the loss, giving each group a temperature of its own inside the exponential ([[Importance tempering]]), and [[liu2021just]] drops the group annotations at training time, upweighting the error set of an early-stopped model. The theory is partial in a specific way: the failure is proved exactly on a two-coordinate Boolean model, the fixes are proved under convexity, homogeneity or extreme imbalance, and the empirical evidence is three or four benchmarks. This page states what each source proves and where each statement stops.

## Intuition

A group is a combination of the label with the value of a spurious attribute ([[Groups given by label and spurious attribute]]). On Waterbirds, $95\%$ of the waterbirds are photographed against water; a model that reads only the background classifies every waterbird correctly and every landbird-on-water wrongly, and it does so while attaining near-perfect accuracy on the training data, because the correlation holds on the training data. The training distribution is a mixture of the group distributions, and the small groups carry little of the average loss: halving the loss on a group that is $5\%$ of the data moves the average loss by $0.025$ of that group's loss — one twentieth, and the whole of the change a group contributes to the average is halved. Average-loss training therefore has no reason to spend capacity on the small groups, and the capacity it has is spent on the correlation that fits most of the data.

The worst-group objective removes that reason: it maximizes over the groups instead of averaging, so a group's loss enters the objective with the weight of the whole objective. But the objective alone does not fix the failure, and this is the central empirical finding of the field: trained to convergence with default regularization, a model fits every group perfectly on the training data under both objectives ([[Training to convergence lets both ERM and group DRO fail on the worst group]]). A model that fits the training data perfectly is optimal on both the worst-case (DRO) and the average training objectives, so the two objectives coincide on the training data and differ only in what they leave out — and what they leave out is the test error of the small groups. The worst group fails at test time not because it is fit badly — the worst-group training accuracy is near-perfect — but because its generalization gap is large while the average gap is small.

The fixes all act on that mechanism. Keeping the model from the perfect fit — a penalty strong enough to prevent it, or early stopping — shrinks the generalization gap of every group, and then the training trade-off between groups decides the test error: ERM sacrifices the worst group's training accuracy, group DRO does not, and the gap between them at test time is large ([[Strong L2 regularization or early stopping lets group DRO reach high worst-group test accuracy]]). Importance tempering changes the loss itself, so that the implicit bias of training separates each group by a margin of its own rather than by one margin for all ([[Importance tempering]]). Just Train Twice keeps the average loss but upweights the examples an early-stopped model gets wrong, which are enriched in the worst group ([[The error set of Just Train Twice is enriched in the worst group]]).

## The smallest model that shows it

The smallest model this wiki has in which the failure is proved, not just measured, is the XOR task with a spurious correlation on the Boolean hypercube, analyzed by [[labonte2026sgd]]: the label is the XOR of two coordinates, and a third coordinate correlates with the label on a fraction $\mathrm{q}$ of the points; a two-layer ReLU network trained by online minibatch SGD learns the XOR only through the spurious coordinate when the correlation is strong enough. (No source calls this or any other model the smallest in which the failure shows; the heading names the page's own plan for it.) The network first drives the majority group — the points where the correlation holds — to full accuracy through the spurious feature, whose weight grows exponentially fast in a first phase; once the majority-group margin is large the spurious feature grows only with a slowdown, while its now-large weight exponentially suppresses the growth of the signal feature: the minority group, whose points are exactly those where the XOR differs from the spurious coordinate, is driven to zero accuracy.

![[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]]

The theorem is stated in the extreme-correlation regime, where the strength of the spurious correlation vanishes with the dimension; at constant strength the source simulates that the signal can eventually be learned and that the spurious feature is not forgotten, and leaves the formal analysis open:

![[The XOR signal can be learned when the spurious correlation is constant, and the spurious feature is not forgotten]]

The same Gaussian core–spurious–noise model that [[lu2022importance]] analyze is a model in which a fix is proved: with a suitable per-group temperature the minimum-norm separator uses the core feature instead of the spurious one (its Theorem 4); and on the earlier example of its reference [2], where ERM and importance weighting have worst-group error above $2/3$, importance tempering achieves better than random worst-group error (its Theorem 5) ([[Importance tempering beats ERM and importance weighting on worst-group error in a Gaussian core-spurious model]]).

## Formal statement

The quantity every statement on this page bounds is the worst-group risk, the largest expected loss over the groups:

![[Worst-group risk]]

The objective that trains for it, and the setting it presumes:

![[Group distributionally robust optimization objective]]

![[Groups given by label and spurious attribute]]

The failure, and the two conditions that remove it:

![[Training to convergence with default regularization]]

![[Training to convergence lets both ERM and group DRO fail on the worst group]]

![[A penalty strong enough to prevent a perfect fit of the training data]]

![[Strong L2 regularization or early stopping lets group DRO reach high worst-group test accuracy]]

The refinement of the same paper that targets the smallest groups directly, adding an estimated generalization gap to each group's empirical risk:

![[Group adjustments to the worst-group risk cut the error on the smallest groups]]

What the objective is, in the convex setting: every group DRO solution is an importance-weighted ERM solution for some weights, and the equivalence fails without convexity; and the online algorithm that optimizes it converges at the standard rate:

![[In the convex setting every group DRO solution is an importance-weighted ERM solution for some weights]]

![[Group DRO's online algorithm converges at the standard rate in the convex setting]]

The loss-side fix, its implicit bias, and what the bound and the geometry say about the temperature:

![[Importance tempering]]

![[Homogeneous model trained by gradient flow below the loss threshold]]

![[Importance tempering assigns each group its own margin in the minimum-norm problem]]

![[Importance tempering with square-root-of-group-size temperatures minimizes the worst-group bound]]

![[Importance tempering extricates minority collapse when the temperature goes on the classifier]]

![[Importance tempering beats ERM and importance weighting on worst-group error in a Gaussian core-spurious model]]

And the fix that needs no group annotations at training time:

![[The error set of Just Train Twice is enriched in the worst group]]

## Evidence and limits

No interactive figure of this wiki plots a group-robustness result, so the page shows none.

The evidence is the three benchmarks of [[sagawa2020distributionally]] — Waterbirds, CelebA, MultiNLI — with a ResNet-50 and a BERT, and the four of [[liu2021just]], which adds CivilComments-WILDS. The numbers are in the statements above: worst-group test accuracies of $60.0\%$, $41.1\%$ and $65.7\%$ for ERM trained to convergence; $21.3\%$ rising to $84.6\%$ under a strong $\ell_2$ penalty and $6.7\%$ rising to $86.0\%$ under early stopping on Waterbirds; worst-group enrichment of $2.2$x to $15.9$x in the JTT error set. The theory is exact where it is exact: the XOR theorem of [[labonte2026sgd]] is a theorem about a specified network, loss and data distribution; the convex equivalence of Proposition 1 of [[sagawa2020distributionally]] holds for every convex loss and convex compact parameter set, with a two-point counterexample breaking it otherwise; the four theorems of [[lu2022importance]] are stated for gradient flow on homogeneous networks, two-layer 2-homogeneous networks, the layer-peeled model and the Gaussian minimum-norm model respectively.

The limits are the ones the sources state. The XOR failure theorem covers the extreme-correlation regime, where the minority proportion vanishes with the dimension; the constant-strength case has simulations and an idealized single-neuron analysis, and its formal treatment is open. The group DRO theorems of [[sagawa2020distributionally]] are about the convex setting: the equivalence with importance weighting fails for the non-convex losses of real networks, which is why the paper's own experiments are the evidence there. The strong penalty did not help on MultiNLI, where only early stopping did. The temperature of importance tempering is not given by a formula that covers every setting: the square-root rule minimizes a bound proved for label shift, and the source's own experiments conclude that the optimal temperature should be tuned manually rather than set from the imbalance ratio alone. JTT's enrichment is a measurement, not a guarantee: the source lists a theoretical understanding of when and why it works as future work. No source reports a benchmark outside the sets its own experiments use, and the group annotations every method except JTT needs at training time are themselves expensive.

## Relation to other ideas

- [[Empirical risk minimization]] is the objective group robustness measures itself against: the failure of [[Training to convergence lets both ERM and group DRO fail on the worst group]] is a failure of ERM first, and the worst-group objective is the fix that does not work on its own in the overparameterized regime.
- [[Overparameterization]] is the regime in which the failure lives: the perfect fit of the training data is what makes the worst-group objective coincide with ERM on the training data, and the departure from it — regularization, early stopping — is what the fixes need.
- [[Shortcut learning]] is the phenomenon the groups formalize: a spurious feature that predicts the label on most of the training data is a shortcut, and the worst group is where the shortcut fails.
- [[Distributionally robust optimization]] is the general form of the objective; the group version restricts the uncertainty set to mixtures of known groups, which is what makes the worst case a maximum over groups and the objective a training target. The page is planned and not written.
- [[Invariant prediction across environments]] is the other route to the same failure: it removes the spurious feature by invariance across environments, where group robustness reweights or relosses the groups inside one environment. The page is planned and not written.
- The implicit bias of [[Implicit bias of homogeneous networks|homogeneous networks]] under the exponential loss carries over to the tempered loss: [[Importance tempering assigns each group its own margin in the minimum-norm problem]] follows the margin theorem of [[lyu2020gradient]], rescaling the margins of the minimum-norm problem that gradient flow reaches, so the bias enforces a margin of each group's own ([[lu2022importance]], Section 2.2).
- The [[Minimum-norm interpolation]] separator is the object the two Gaussian-model results compare: the separator of each choice of feature, whose norm decides which feature the training reaches ([[lu2022importance]], Theorems 4 and 5).