---
type: framework
summary: "Generalization as compression: the best model is the one that describes the data most briefly."
home:
  - "[[Frameworks]]"
  - "[[Generalization]]"
prerequisites: []
review: draft
---

> [!claim]
> The minimum description length principle chooses the model under which the data has the shortest code, and for a regular model the code length of each universal code the survey reviews is the negative log-likelihood plus half the number of parameters times the logarithm of the sample size, up to a constant.

**Minimum description length** (MDL) is a principle for choosing among models and for estimating within one: the model to prefer is the one that compresses the data most. It is a framework rather than a single theorem, and it produces statements of three kinds. The best stand-in for a model is pinned down exactly, as the distribution on samples with the smallest worst-case regret, and that smallest regret is a number attached to the model, its [[Stochastic complexity]]. For a regular model that number has an asymptotic expansion, half the number of parameters times the logarithm of the sample size plus a constant, which is where the penalty of the Bayesian information criterion comes from. And when the rule that minimizes description length is required to fit the data exactly, the framework gives bounds on the error of the resulting predictor; [[manoj2023interpolation]] analyses that case, while [[grunwald2019minimum]] discusses perfect fitting only in its Section 6.4, in terms of flat minima and PAC-Bayes bounds.

The framework is a theory of inductive inference in the sense of statistics: it says which model to believe, not which network to train. Its statements are about codes and about distributions on samples, and its link to a trained network is made through bounds on generalization rather than through a theorem about gradient descent. That is what makes it useful on this wiki and what limits it, and both are set out below.

## The idea

A model is a family of distributions, and a universal distribution is one distribution that stands for the whole family.

![[Universal distribution]]

The principle replaces the question "which distribution in the model fits best?" by "which single distribution on samples should stand for the model?". The first question has a trivial answer that overfits: the largest model contains a distribution that puts probability one on any sample, so the fit can always be made perfect by enlarging the model. The second question cannot be answered that way, because a distribution on samples has total mass one, and a high probability on one sample is paid for by a low probability on others. The survey states this as the reason the principle resists overfitting, and notes that the same argument underlies the Bayesian Occam's razor, with the difference that the distribution standing for the model need not be a Bayesian mixture.

Among the distributions that can stand for a model, one is singled out by a worst-case criterion. For a sample $z^n$, the regret of a distribution $u$ is its code length minus the code length of the best distribution in the model on that sample, and the best stand-in is the one whose regret is smallest in the worst case over samples.

![[The normalized maximum likelihood distribution minimizes the worst-case regret]]

The distribution that attains the bound is the [[Normalized maximum likelihood distribution]], and the value attained is the [[Stochastic complexity]] of the model.

![[Stochastic complexity]]

The definition is an integral over every sample of the largest likelihood in the model, which is why the stochastic complexity is a property of the model and the sample size alone: it does not depend on the data that were seen. [[grunwald2019minimum]] calls the resulting procedure a one-part code, in contrast with the two-part code of the original 1978 paper, in which the parameters are encoded first, on a discrete grid, and the data afterwards with the help of the parameters. The two-part code is still important in practice, and [[grunwald2019minimum]] reports that it is a special case of the normalized maximum likelihood distribution, with a luckiness function that is a probability mass function on the grid.

For a regular model the stochastic complexity has a closed asymptotic form, and the code length of each of the universal codes the survey reviews inherits it.

![[The code length of a regular model is its negative log-likelihood plus half the number of parameters times the log of the sample size]]

This is the MDL or BIC expansion, and it is where the framework meets practice: the criterion is the negative log-likelihood plus a penalty of half the number of parameters times the logarithm of the sample size. The penalty does not depend on the prior or the luckiness function, only on the number of parameters of the model, and the survey uses the expansion to show that, when the generalized Jeffreys integral is finite, the Bayesian mixture with the Jeffreys prior and the normalized maximum likelihood distribution become indistinguishable to leading order ([[grunwald2019minimum]], Section 2.2).

Estimation within a model is the same minimization. The parameter that minimizes the code length of the data plus the code length of the parameter is the estimator the principle returns, and it is a penalized maximum likelihood estimator.

![[MDL estimator]]

[[grunwald2019minimum]] shows in its Section 2.3 that model selection and estimation are one problem here: the criterion that selects a model is the same one that selects the parameters within it, once the model index is treated as one more parameter with a code length of its own. The survey notes in its Example 4 that the Lasso is an instance of the estimator above, with a luckiness function that is exponential in the sum of the absolute values of the coefficients, and reports in its Section 6.2 that general penalized estimators can be read as minimizing a one-part code length, as long as the stochastic complexity $\operatorname{comp}_1(\mathcal{M}, v)$ is bounded.

## A worked example

Take the Bernoulli model on $n$ bits: the model is the family of distributions in which each bit is one with probability $\theta$, and the maximum likelihood estimate is the fraction of ones. The [[Stochastic complexity]] with a constant luckiness function is the logarithm of a sum over the number of ones, which [[grunwald2019minimum]] writes out in its Example 3 as

$$\operatorname{comp}(\mathcal{M}) = \log \sum_{n_1=0}^{n} \binom{n}{n_1} \left(\frac{n_1}{n}\right)^{n_1} \left(1 - \frac{n_1}{n}\right)^{n-n_1} ,$$

and reports to be within a constant of $\frac{1}{2} \log n$. The code length of the normalized maximum likelihood distribution on a sample with $n_1$ ones is therefore the negative log-likelihood, $n$ times the binary entropy of $n_1/n$, plus about half the logarithm of $n$: the model pays half the logarithm of the sample size for its one parameter, and nothing more. A model with $k$ parameters pays $\frac{k}{2} \log n$, which is the expansion above, and the difference between two models is what the criterion compares.

The second worked example is the one that matters for deep learning, and it is the opposite case: a rule with enough freedom to fit the sample exactly, so that there is no training error to trade against the description length. The rule is the one that returns the shortest program that fits every example.

![[Interpolating minimum description length rule]]

The framework's question about such a rule is whether insisting on a perfect fit destroys the prediction, and the answer is that it does not destroy it but does damage it in a measured way.

![[An agnostic bound on the error of interpolating minimum description length]]

The bound is the finite-sample statement, and it competes with the best predictor at the same sample size, with the error transformed by the function $\ell_{\mathrm{ag}}$ and a term of the order of the description length of the competitor plus the logarithm of the sample size, over the sample size. For the well-specified case, in which the labels are a fixed predictor corrupted by noise that does not depend on the input, the framework gives an exact limit.

![[Interpolating minimum description length converges to twice the Bayes error under random label noise]]

The limit is twice the Bayes error times one minus the Bayes error, which [[manoj2023interpolation]] describes as the error of a predictor that samples a label from the posterior instead of taking the more likely one. That is the precise sense in which the interpolating rule overfits: it is not consistent, and its error does not go to the Bayes error, but it stays strictly below one half for every noise level below one half, so the overfitting is [[Tempered overfitting|tempered]] rather than catastrophic.

## What it has explained

### Model selection and the Bayesian information criterion

The expansion above is the origin of the Bayesian information criterion, and the framework explains why a penalty of half a parameter per logarithm of the sample size is the right one for a regular model: it is the price of the model's parameters in the code, and choosing the model with the shortest total code is choosing the model with the best worst-case compression. [[grunwald2019minimum]] reports in its Section 6 that model selection by any of the universal distributions it reviews is consistent in wide generality, for independent data and exponential families, and that the asymptotic expansions give the rates.

The consistency rests on one inequality about codes, which is worth stating because it is where the guarantee comes from and where it fails.

![[The no-hypercompression inequality bounds the evidence against a simple null hypothesis]]

When the null is true, an alternative that compresses the data better by $K$ nats has probability at most $2^{-K}$, so the difference in code length behaves like a $p$-value, and the survey reports that this property underlies the proofs of all of its consistency and rate-of-convergence results. It also reports that the inequality needs the true distribution to be in the model class: for a misspecified class the proofs would need it to hold with the closest distribution in the class in place of the true one, and it need not hold. That is the failure the survey sets out in its Section 6.3, and it means that a misspecified model class can be selected wrongly for every large sample.

### The generalization puzzle of overparameterized models

The puzzle the framework speaks to is the one that [[Benign overfitting]] names: a model with more parameters than samples fits the training data exactly, including its noise, and yet predicts well. The interpolating rule is the extreme case of this, since it fits the sample by construction, and its error under random label noise is twice the Bayes error, which is a fixed function of the noise and of nothing else. [[grunwald2019minimum]] reviews this line of work in its Section 6.4 and places it next to the older observation that a flat minimum can be described with fewer bits than a sharp one, because the weights of a flat minimum need less precision to keep the training error low. The survey is careful about the status of that argument: the direct use of the principle, in which one hunts for the shortest description of the data, is what the rest of the survey develops, and the use in which one only notes that a trained parameter vector admits a short description is less precise, and is made precise instead by the bounds of [[PAC-Bayes bounds]].

### Compression as a bound on generalization

The framework's general claim is that a short description of the parameters, together with a short description of the data given the parameters, bounds the error on new data. [[grunwald2019minimum]] reports in its Section 6.4 that the PAC-Bayesian bounds make this claim precise: for a classifier, the generalization error is bounded by a quantity that falls as the number of bits needed to describe the parameters falls and as the number of bits needed to describe the data given the parameters falls, and the survey notes that the results and their proofs are close to those of the MDL convergence theorems. The same survey reports in its concluding remarks that for probability models whose distributions are exponential in a bounded loss, the stochastic complexity can be bounded in terms of the Rademacher complexity of the function class, which is the bridge between this framework and the uniform-convergence bounds of statistical learning theory.

## Where it stops working

- **It is not consistent when the rule interpolates.** The limit of the interpolating rule is twice the Bayes error, not the Bayes error, so the predictor returned by this route does not converge to the best predictor. The framework describes the damage precisely and does not remove it; the rule that balances the training error against the description length, which [[manoj2023interpolation]] compares with, is consistent when the Bayes predictor has a finite description ([[manoj2023interpolation]], Section 1).
- **Consistency needs the model class to contain the truth.** [[grunwald2019minimum]] reports that MDL and Bayesian inference can select a suboptimal model for every large sample when all the models are wrong, and that the failure comes from the [[The no-hypercompression inequality bounds the evidence against a simple null hypothesis|no-hypercompression inequality]] holding relative to the closest distribution rather than the true one. Its remedy is a generalization of the likelihood, with an exponent learned from the data, which is no longer the plain principle.
- **The exact distribution is hard to compute.** The [[Normalized maximum likelihood distribution]] needs an integral over every sample of length $n$, which is a sum over exponentially many sequences for discrete data and diverges for most models on unbounded outcome spaces with a constant luckiness function. The survey's answer is a nonuniform luckiness function, or one of the cheaper universal distributions, and it reports that the normalized maximum likelihood distribution can be evaluated explicitly only for some families.
- **The interpolating rule is uncomputable.** The shortest program that fits a sample cannot be found by any program, and the analysis of the interpolating rule is about a reference rule rather than an algorithm. The paper that proves the bounds notes that its results do not extend to the rule that minimizes runtime or the number of edges of a network, which are the computable relatives of the rule, because the short program it constructs has double-exponential runtime.
- **It is not a theory of networks.** Every statement above is about a statistical model, a code or a program, and none of them is about a trained network of a particular architecture. The framework's route to networks is through bounds on generalization: the survey's PAC-Bayesian bounds apply to any classifier, including a deep network, while the bounds of [[manoj2023interpolation]] are for a rule that fits the sample exactly. What the framework says about a network is what a bound says about it, and the survey presents the connection as an explanation of the phenomenon and not as a theorem about training.
- **The luckiness function is a choice.** The stochastic complexity, and with it the code length of every model, depends on the luckiness function, which the user supplies. The source argues that a worst-case criterion often makes one choice preferable, and that a constant function is the default when the integral converges, but the choice remains an input to the method rather than a consequence of it.
