---
type: concept
summary: "The conditions under which the excess risk falls as one over the sample size instead of one over its square root."
home: "[[Generalization]]"
prerequisites: ["[[Empirical risk minimization]]", "[[Population risk]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> Fast rates are excess-risk bounds of order $1/n$ instead of $1/\sqrt{n}$, obtained when the loss and the distribution control the random fluctuation of the excess loss, as the central and Bernstein conditions do.

**Fast rates** are bounds on the [[Excess risk|excess risk]] of a learning algorithm that fall as $O(1/n)$ in the number of training examples $n$, rather than at the slower $O(1/\sqrt{n})$ rate of a worst-case uniform convergence bound. The distinction matters because a faster rate means a fixed accuracy needs far fewer examples. The conditions that make fast rates possible are well understood for bounded losses: [[vanerven2015fast]] unifies many of them under a one-sided exponential moment condition, the central condition, and its special cases, and proves that empirical risk minimization on a finite class has excess risk of order $(\log(1/\delta)+\log N)/n$ with high probability. The same survey records that fast rates are not available uniformly for every class or every distribution, and that much remains open for unbounded losses.

## Intuition

A uniform convergence bound controls the gap between the empirical and population risks of *every* predictor in a class at once. That worst case is what produces the slow rate. In the simplest case of a finite class of size $N$, the empirical average of each loss concentrates around its expectation with fluctuation of order $1/\sqrt{n}$, and a union bound over the class adds a $\sqrt{\log N}$ factor; the survey writes the resulting rate, up to logarithmic factors, as a power of the complexity over $n$ with exponent between $1/2$ and $1$ ([[vanerven2015fast]], Section 2.1). The survey recalls the historical contrast of Vapnik and Chervonenkis: in the realizable case, where some predictor in the class makes almost no error, empirical risk minimization achieves a fast $O(1/n)$ rate, whereas in the worst agnostic case the best uniform bound is $O(1/\sqrt{n})$.

The way out of the worst case is to use the relation between the size of the excess loss and its fluctuations. If the variance, or the second moment, of the excess loss of each predictor is controlled by a power of its expected excess loss, deviations of the empirical excess risk are small compared with the excess risk itself, and empirical risk minimization can reject every predictor whose excess risk is above the threshold. This is the content of the Bernstein condition. The central condition is a one-sided exponential moment version of the same idea, which controls the cumulant generating function of the negative excess loss; the survey shows that the two conditions are equivalent for bounded losses, up to the relation between their rate functions ([[vanerven2015fast]], Sections 5.1 and 7).

Fast rates therefore depend on the relation between the loss, the distribution and the hypothesis class, not on the size of the class alone. The survey stresses that when the class is not convex one cannot attain a uniform fast bound for empirical risk minimization, and it is not known in general whether any algorithm attains fast rates ([[vanerven2015fast]], Section 1). Its fast-rate theorem is stated for bounded losses; for unbounded losses the central and Bernstein conditions can separate (Section 5.2).

## The smallest model that shows it

Take binary classification with the [[Zero-one loss|zero-one loss]] on a finite [[Hypothesis class|hypothesis class]]. If some predictor in the class is correct almost surely on a new example, the problem is realizable: the smallest risk is zero. The survey records that empirical risk minimization then has the fast $O(1/n)$ rate of Vapnik and Chervonenkis, in contrast with the $O(1/\sqrt{n})$ pessimistic rate ([[vanerven2015fast]], Section 1).

The [[Bernstein condition]] makes the reason visible at this endpoint. When the optimal predictor in the class has zero risk, its zero-one loss is zero almost surely, so the squared excess loss of any predictor equals its excess loss, and the $(1,1)$-Bernstein condition holds. [[alquier2024introduction]] gives the same observation for any loss in $[0,C]$: if the optimal risk is zero, the squared excess loss is bounded by the bound on the loss times the expected excess loss, which is the Bernstein condition with constant $C$ (Example 4.2.2). For the zero-one loss that constant is one. The classification result below turns the exponent into the full range of intermediate rates: $\beta=1$ is the fast $O(1/n)$ endpoint, and smaller $\beta$ describes a noisy decision boundary.

## Formal statement

The quantity bounded by a fast-rate theorem is the excess risk of the predictor an algorithm returns.

![[Excess risk]]

Two conditions on the decision problem supply the fast rate in the survey. The first is a one-sided exponential moment condition that controls the upper tail of the negated excess loss.

![[Central condition]]

The second bounds the second moment of the excess loss by a power of its mean; the special case with exponent $1$ is the Bernstein assumption used in the PAC-Bayes bounds of [[alquier2024introduction]].

![[Bernstein condition]]

The survey's fast-rate theorem for empirical risk minimization assumes in addition that the class has finitely many predictors.

![[Finite hypothesis class]]

Under these conditions, empirical risk minimization has a high-probability bound on its excess risk that decays as $1/n$.

![[The strong central condition gives a fast rate for empirical risk minimization on a finite class]]

The bound is an exact oracle inequality: the leading factor of the optimal class risk is one, and the excess risk is bounded by an explicit constant times $(\log(1/\delta)+\log N)/n$. The survey extends the same order of bound to VC-type classes whose covering numbers grow as a power law ([[vanerven2015fast]], Theorem 7.57). It also shows that, for bounded losses, the central condition is equivalent to a generalized Bernstein condition (Theorem 5.41), and that a weakened form of the central condition gives intermediate rates given by the inverse of the map `x ↦ x v(x)` on a finite class ([[vanerven2015fast]], Corollary 7.58).

The Bernstein condition itself yields the continuum of rates in classification.

![[The Bernstein condition interpolates classification rates between root n and n]]

At exponent $\beta=1$ the rate is $O(1/n)$; at exponent $\beta$ near zero it approaches the slow $O(1/\sqrt{n})$ rate. In well-specified classification the condition corresponds to a Tsybakov margin condition with exponent $\beta/(1-\beta)$ ([[vanerven2015fast]], Example 2.3).

## Evidence and limits

The fast-rate theorem above is proved for bounded losses and finite classes, and the survey proves its extension to VC-type classes and the intermediate-rate corollary. The route is the Cramér–Chernoff method: the central condition bounds the cumulant generating function of the negative excess loss at a scale proportional to its mean, and a union or covering argument over the class gives the high-probability oracle inequality ([[vanerven2015fast]], Section 7).

The phenomenon is not restricted to deterministic classifiers. In the PAC-Bayes setting, [[alquier2024introduction]] proves an oracle inequality for the Gibbs posterior in which, under a Bernstein assumption with bounded loss, the excess risk over a finite parameter set is at most a constant times the logarithm of the number of parameters divided by $n$ (Theorem 4.2.5 and Example 4.3.1). Without the Bernstein assumption the corresponding oracle bound is of order $1/\sqrt{n}$ (Example 4.1.2 of the same tutorial).

The limits of the fast-rate theory are part of what the survey shows.

- **Unbounded losses break the equivalence.** For the log loss of a normal location family, the survey's Example 5.44 has the central condition and a fast expected excess risk of $1/(2n)$ for empirical risk minimization, while the $(1,B)$-Bernstein condition fails for every constant $B$. Conversely, Example 5.45 gives a squared-loss problem whose losses have polynomial tails and that satisfies a generalized Bernstein condition with a linear rate function, while its central condition fails for every allowed rate function ([[vanerven2015fast]], Section 5.2).
- **Fast rates are not uniform for nonconvex classes.** The survey states that when the hypothesis class is not convex one cannot attain a uniform fast bound for empirical risk minimization, and it is not known whether fast rates are possible for any algorithm in that case; the non-uniform bounds one can obtain there necessarily depend on the relation between loss, class and distribution, while the survey's central-condition bounds are uniform over the distributions in the class ([[vanerven2015fast]], Section 1).
- **The central condition implies fast rates here only for bounded losses.** The survey notes that it proves fast rates from the central condition only for bounded loss functions, while the unbounded case in the standard sense is left open ([[vanerven2015fast]], Section 8).
- **Optimality is not established.** The survey says it focused on showing the equivalence of fast-rate conditions and not on showing that one can actually always obtain fast rates under these conditions, and it leaves as open characterizing when the resulting rates are minimax optimal and which proper algorithms attain them ([[vanerven2015fast]], Section 8).

[[vonluxburg2008statistical]] describe assumptions on the underlying distribution as a departure from the agnostic worst-case viewpoint, and note that guarantees proved under such assumptions may be misleading when the assumptions fail (Section 6.1 and Section 7.4).

## Relation to other ideas

**Uniform convergence and capacity.** [[Uniform convergence]] bounds the gap between empirical and population risk uniformly over a class and gives the slow rate; [[Rademacher complexity]] is one measure of the capacity that enters such bounds. Fast-rate theorems use a condition on the loss and distribution instead of capacity alone, and the survey's finite-class bound still pays the capacity cost $\log N$ ([[vanerven2015fast]], Theorem 7.56).

**Margin theory.** In well-specified classification the Bernstein condition is a form of the Tsybakov margin condition, so the margin controls how fast the excess risk falls ([[vanerven2015fast]], Example 2.3 and Example 5.42). The wiki's page on [[Margin theory]] discusses margins of trained classifiers and their use in capacity bounds; the margin condition here is a condition on the label distribution near the decision boundary rather than on the margin of a trained predictor.

**PAC-Bayes bounds.** [[PAC-Bayes bounds]] bound the expected error of a randomized predictor by its empirical error plus a complexity term over $n$. Under the Bernstein assumption the complexity term becomes an excess-risk oracle bound of order $1/n$ for the Gibbs posterior ([[alquier2024introduction]], Theorem 4.2.5).

**What is open.** The survey lists as open how to weaken the central condition so that its equivalences and fast-rate consequences hold for unbounded losses, and how to characterize when the rates attained under these conditions are minimax optimal and which proper algorithms can attain them ([[vanerven2015fast]], Section 8). It also notes that a version of the Bernstein condition can hold when risk minimizers are not unique, suggesting that the central condition may sometimes be stronger than necessary ([[vanerven2015fast]], Section 8). The page [[Generalization]] places these classical conditions beside the extra assumptions needed to explain why overparameterized networks generalize.
