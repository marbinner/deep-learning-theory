---
type: foundation
summary: How sums and smooth functions of independent random variables concentrate around their mean, and which of the four bounds applies under which hypothesis.
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A quantity computed from independent random variables deviates from its mean by more than a threshold with a probability that falls exponentially in the threshold. For Hoeffding's, McDiarmid's and the sub-Gaussian bound the exponent is the squared threshold, and the constant in it is what the assumptions on the variables decide: bounded values give Hoeffding's bound, a bounded sensitivity of a function of the whole sample gives McDiarmid's, and a Gaussian moment generating function gives the sub-Gaussian tail. Bounded and centred values with a bound on the variances give Bernstein's bound, whose exponent is Gaussian for a small deviation and linear in the threshold for a large one.

A concentration inequality turns a statement about an average into a statement about one draw. In learning theory the draw is the training sample, and the quantity is the gap between the empirical risk and the risk, or the value of a loss that a trained network attains: the inequality is how a bound on an expectation becomes a bound that holds with probability at least $1-\delta$ on the sample that was drawn. The review of [[zhang2021concentration]] collects the bounds that statistical inference uses, from the distribution-free ones to the sub-Gaussian, sub-exponential, sub-Gamma and sub-Weibull tails, and the monograph of [[raginsky2013concentration]] develops three routes to them. This page states the chain of two inequalities that most of them follow from, and four of the bounds, under the hypotheses that each needs and in the wiki's notation.

> [!notation]
> - $\delta$ — the failure probability of a bound: it holds with probability at least $1 - \delta$.

Every statement on this page is a general probability inequality, of the kind that [[zhang2021concentration]] reviews, so none of them names a model system or an architecture: each holds for every distribution that meets the hypothesis it states on the random variables, whatever the model and the algorithm are, and each note records this as independence of every part of the setup. What changes from one application to another is that hypothesis — the boundedness of the variables, their variance, the sensitivity of a function of them, or the growth of their moment generating function — and it is what a paper checks when it applies a bound.

## Definition

The bounds below concern a real-valued random variable, or a function $g(Z_1, \dots, Z_n)$ of several. The **concentration inequalities** proper are bounds on how far such a quantity can be from its mean whose right-hand side falls exponentially in the threshold; Markov's inequality, from which the chain starts, gives a polynomial one and needs no independence. For the bounds proper the question is always the same: for a threshold $\varepsilon > 0$, how large can $\mathbb{P}(|g - \mathbb{E}g| \ge \varepsilon)$ be? The answer is obtained in two steps, as [[zhang2021concentration]] lays them out in its Section 2: [[Markov's inequality]], which bounds the probability that a variable exceeds a threshold by the expectation of a non-decreasing positive function of it divided by that function's value at the threshold; and then the same inequality applied not to $g$ but to an increasing function of $g$, where the exponential is the choice that makes the bound sharp. That second step is [[Chernoff's inequality]], and it reduces the problem to a bound on the moment generating function of $g$.

The class of variables for which the moment generating function is bounded by that of a Gaussian is the one for which Chernoff's inequality gives a Gaussian tail. It is the class that the wiki's conditions on inputs ([[Sub-Gaussian linear regression]]) and on losses ([[Sub-Gaussian loss for every hypothesis]]) name, and [[zhang2021concentration]] defines it in its Section 3.

![[Sub-Gaussian random variable]]

The parameter $\kappa$ is the scale of the tail, not its variance: as [[zhang2021concentration]] defines it, a Gaussian variable with variance $\sigma^2$ has $\kappa = \sigma$, and a mean-zero variable confined to an interval has $\kappa$ equal to half the length of the interval. The definition asks for the bound at every $s$, positive and negative, so it controls both tails. From it, Chernoff's inequality gives the Gaussian tail that is the first of the bounds below.

## Facts used in this wiki

The bounds of Hoeffding, Bernstein and the sub-Gaussian tail all come from Chernoff's inequality applied with a different bound on the moment generating function. [[zhang2021concentration]] states the chain in its Section 2 and Section 5: Markov's inequality, then the exponential choice that gives Chernoff's bound, then Hoeffding's lemma for a bounded variable, the sub-Gamma moment generating function bound of equation (31) for a bounded variable whose variance is known, or the Gaussian bound of the definition; for a sum, the moment generating function is the product over the independent variables, and Bernstein's inequality then takes the sub-Gamma tail of Lemma 5.6. McDiarmid's inequality takes a different route, the martingale method of [[raginsky2013concentration]].

**Markov's inequality, and the exponential tilt that sharpens it.** The first moment is enough for a polynomial tail, and no assumption beyond a finite expectation is needed; this is Lemma 2.1 of [[zhang2021concentration]].

![[Markov's inequality]]

The choice of the function is what a proof optimizes, and the choice with an exponential is the one that [[zhang2021concentration]] makes in its Proof 2.4. The exponential gives the sharpest bound that a moment generating function can supply, and the only remaining work is to bound that function.

![[Chernoff's inequality]]

The infimum over $s$ is where the constants of the bounds that follow from Chernoff's inequality come from: as the proof of [[zhang2021concentration]] shows, for independent variables the moment generating function of a sum is the product of the moment generating functions of its terms, and the bound on each term is what the hypothesis supplies.

![[A sub-Gaussian random variable has a Gaussian tail]]

The bound is the one that a Gaussian with the same variance proxy has, up to the factor two of the two tails, and Proposition 3.11(a) of [[zhang2021concentration]] states it. It is also the reason a sub-Gaussian assumption is enough for a proof: any step that needs a tail bound can use this one, with the constant that the assumption supplies.

**Hoeffding's inequality: independent bounded variables.** The hypothesis is that each variable is confined to an interval, and, as Corollary 2.7 of [[zhang2021concentration]] shows, the bound depends only on the lengths of the intervals, not on the variances.

![[Hoeffding's inequality]]

This is the bound to use when nothing is known about a variable beyond its range, as for a loss that takes values in a bounded interval such as $[0, 1]$. It is distribution-free, and it needs the variables to be independent but not identically distributed. [[zhang2021concentration]] records that the same inequality is often quoted with other constants (its Section 2 gives the sharper form it uses, from Bosq 1998), so a reader who compares two papers should compare the constants as well as the exponents.

**Bernstein's inequality: a bounded variable with a small variance.** The hypothesis adds the variances and asks the variables to be centred, as Corollary 5.1 of [[zhang2021concentration]] states it, and the bound uses the variances as well as the range.

![[Bernstein's inequality for bounded random variables]]

The exponent has two terms, one in the sum of the variances and one linear in the threshold and in the bound $M$. For a small deviation the first dominates, and the bound behaves as a Gaussian with the variance of the sum. For a sample mean of a variable whose variance is small compared with its squared range, Example 5.2 of [[zhang2021concentration]] shows that for large $n$ Bernstein's confidence interval is substantially shorter than Hoeffding's, and gives the smaller-$n$ conditions under which Hoeffding's interval is the more accurate.

**McDiarmid's inequality: a function of the whole sample.** The quantity need not be a sum: as Lemma 2.9 of [[zhang2021concentration]] says, it is any function of the variables that satisfies the bounded difference condition. That condition is that changing one of the variables changes the function by at most a constant, and the bound is Hoeffding's with the interval lengths replaced by those sensitivities.

![[McDiarmid's inequality]]

This is the form in which a concentration inequality reaches a function of the whole training sample, such as the empirical risk of a hypothesis or a generalization gap. The constants $c_i$ are how much one example can change the quantity, and that sensitivity is what a stability argument bounds. [[raginsky2013concentration]] notes that this bound improves the exponent of the Azuma-Hoeffding inequality by a factor of four.

## The smallest example

Take $n$ independent Bernoulli variables with the same probability of success, and let $g$ be their average. [[Hoeffding's inequality]], in the form of Corollary 2.7(b) of [[zhang2021concentration]], applies with $\alpha_i = 0$, $\beta_i = 1$ and gives

$$\mathbb{P}\left( \left| \frac{1}{n}\sum_{i=1}^{n} Z_i - \mathbb{E}Z_1 \right| \ge \varepsilon \right) \le 2\mathrm{e}^{-2n\varepsilon^2}.$$

The bound of [[zhang2021concentration]] contains no probability: it is the same whatever the probability of success. For a deviation of one tenth it gives $2\mathrm{e}^{-0.02n}$, which is $0.27$ at $n = 100$ and $4 \times 10^{-9}$ at $n = 1000$; the right-hand side set equal to $\delta$ and solved for $n$ gives the sample size at which the sample mean is within a tenth of its expectation with probability at least $1-\delta$, namely $n \ge 50\log(2/\delta)$.

## Evidence and limits

The statements that [[zhang2021concentration]] and [[raginsky2013concentration]] collect are theorems about arbitrary random variables; the bounds for a sum or a function of several variables need them to be independent. Their scope is exactly their hypotheses, and three limits are worth stating.

- **Independence is not decoration.** Every bound on this page that concerns a sum or a function of several variables needs them to be independent, and the moment generating function of a sum factorises only then; Markov's and Chernoff's inequalities themselves are about one variable and need no independence. The martingale method of [[raginsky2013concentration]] is a route to bounds without independence, and it is not stated here.
- **The constants are the source's.** The exponential rate is universal, but the constant in front and the exact denominator differ between derivations. The review states the constants of the versions it collects, and it says where its own sharper constants come from; a bound copied without its constant can be off by a factor in the exponent.
- **A bound for one quantity is not a bound for a class.** To hold for every hypothesis in a class at once, the bound is combined with a union bound over the class, and the logarithm of the size of the class enters the bound; [[Uniform convergence bound in terms of the shattering coefficient]] states the result, whose capacity term is that logarithm.

The page says nothing about a particular network, a particular dataset or a particular training run: a statement about arbitrary random variables cannot. When a paper applies one of these bounds to a network, the hypothesis — a bounded loss, a sub-Gaussian loss, independent examples — is the part that has to be checked, and it is the part that a reader should compare with the experiment.

## Where it is used

- [[Uniform convergence]] is the programme that turns a bound on one function into a bound that holds for a whole class at once; [[Uniform convergence bound in terms of the shattering coefficient]] carries it out with the Chernoff bound, a union bound over the class and the shattering coefficient.
- [[Generalization error is bounded by the conditional mutual information of a supersample]] uses Hoeffding's lemma for a loss in $[0, 1]$. [[Generalization error is bounded by the input-output mutual information]] and [[Generalization error is bounded by the individual-sample mutual information]] rest on the sub-Gaussian condition [[Sub-Gaussian loss for every hypothesis]], whose definition is on this page.
- [[The test loss of a language model is bounded by its empirical loss and its compressed size]] applies Hoeffding's inequality to a fixed hypothesis and then a union bound weighted by a prior over a finite hypothesis space.
- [[Sub-Gaussian linear regression]] and [[Sub-Gaussian linear regression with correlated covariates]] are the conditions on inputs and noise under which the benign-overfitting results hold, among them [[Effective ranks characterize benign overfitting in linear regression]]; the definition of sub-Gaussianity on this page is the one those conditions use.
- [[PAC-Bayes bound controls the test error of a randomized classifier]] is a bound of the same high-probability form; its complexity term is a divergence from a prior rather than the logarithm of the size of a class.
