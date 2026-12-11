---
type: concept
summary: "Minimax rates of deep ReLU estimators for smooth and compositional targets."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> For a target that is a composition of low-dimensional Hölder-smooth maps, an empirical risk minimizer over sparse deep ReLU networks attains prediction error of the order of a compositional rate whose exponent does not carry the input dimension; no estimator does better than that rate uniformly over the class when the input design has a density bounded above and below and no deeper layer adds dimensions (Theorem 3); and on a single-index target, wavelet series estimators cannot attain the network rate (Theorem 4) ([[schmidt2020nonparametric]], Theorems 1, 3 and 4).

**Nonparametric regression with deep networks** is the study, for the regression model of the source — inputs in the unit cube $[0,1]^d$, i.i.d. standard normal label noise independent of the inputs ([[schmidt2020nonparametric]], Section 1, model (1)) — of how fast the prediction error of a deep network estimator falls with the sample size, and what the input dimension has to do with it (Section 3). The classical answer assumes only that the target has smoothness $\beta$ in $d$ variables, and then the minimax rate of the prediction error is $n^{-2\beta/(2\beta+d)}$: since the input dimension in deep learning applications is large, these rates are extremely slow, and the huge sample sizes encountered in practice do not compensate for them (Section 3). The alternative this page states is a structural assumption on the target instead of plain smoothness: the target is a composition of maps whose components each depend on few variables and are Hölder-smooth. On that class, an estimator whose empirical risk is within the stated gap of the minimum over the class attains a rate whose exponent does not carry the input dimension; no estimator does better than that rate uniformly over the class when the design has a bounded density and no deeper layer adds dimensions; and on a single-index target the wavelet series estimators of the source provably cannot attain the network rate. The page sits in the [[Generalization]] hub beside [[Approximation rates]], which measures cost against accuracy rather than sample size, and [[Curse of dimensionality]], which names the phenomenon the compositional class escapes.

## Intuition

The rate $n^{-2\beta/(2\beta+d)}$ carries the dimension, and the source says it is extremely slow because the input dimension in deep learning applications is large (Section 3); why the dimension sits in the exponent is the account of [[Curse of dimensionality]]. A composition escapes this: if the target is $g_Q \circ \ldots \circ g_0$ and every component of every $g_i$ depends on at most $u_i$ of its inputs with $u_i$ small, then the smoothness that matters for layer $i$ is not $\beta_i$ alone but the *effective smoothness* $\beta_i^\star$, the index of layer $i$ times the indices of the layers above, each capped at one, because a layer above only needs to compose with a function that is as smooth as the cap allows. The compositional rate takes the worst of the one-dimensional rates of these effective smoothnesses,

$$r_n = \max_{i=0,\ldots,Q} n^{-\frac{2\beta_i^\star}{2\beta_i^\star + u_i}},$$

and the exponent carries only the active-variable count $u_i$ of one layer, not the input dimension (Section 3, Eq. (7)).

The estimator side is sparsity. The class of networks considered has every parameter bounded in absolute value by one and at most $s$ of the parameters nonzero, with $s$ of the order $n r_n \log n$: far fewer active parameters than a fully connected network of the same depth and width has ([[schmidt2020nonparametric]], Section 2). The proof of the risk bounds is based on two ingredients: an oracle inequality for the sparse class, which bounds the risk of any estimator in the class by the best approximation error in the class plus the gap between its empirical risk and the minimum (Theorem 2), and an approximation construction that writes a function of the composition class as a network of the stated depth and number of active parameters (Theorem 5, Lemma 3). The price of a training procedure that does not reach the minimum over the class enters as the gap $\Delta_n$ between its expected empirical risk and the minimum, and an empirical risk minimizer has gap zero.

The third statement is the comparison with a classical method. On a single-index target, a Hölder-smooth function of the sum of all coordinates, wavelet series estimators are unable to take advantage of the composition structure: they suffer from the curse of dimensionality here, while neural networks achieve fast rates (Section 5).

## The smallest model that shows it

The smallest instance of the class is the additive model. An additive target $f^\star(x_1, \ldots, x_d) = \sum_{i=1}^{d} f_i(x_i)$ with each $f_i$ in a univariate Hölder ball of smoothness $\beta$ is the composition $g_1 \circ g_0$ with $g_0$ the vector of the univariate functions and $g_1$ the sum: each component of $g_0$ depends on one variable, and $g_1$ is infinitely smooth (Section 4). The effective smoothnesses of the source's class are $\beta$ and $(\beta \vee 2) d$, the active-variable counts are $1$ and $d$, and the compositional rate works out to $n^{-2\beta/(2\beta+1)}$ up to the depth factor: with a network of depth of the order of $\log n$ and $s \asymp n^{1/(2\beta+1)} \log n$ active parameters, the prediction error of a near-minimizer is at most

$$n^{-\frac{2\beta}{2\beta+1}} \log^3 n + \Delta_n,$$

which coincides up to the $\log^3 n$ factor with the minimax rate for one-dimensional $\beta$-smooth functions (Section 4). The same input dimension $d$ that makes the plain smoothness rate $n^{-2\beta/(2\beta+d)}$ hopeless in high dimension does not appear in the exponent. Generalized additive models and sparse tensor decompositions are further instances of the class, and their rates do not carry the input dimension either (Section 4).

## Formal statement

The setting is the regression model of [[Regression model with inputs in the unit cube and normal noise]] — inputs in the unit cube, i.i.d. standard normal label noise independent of the inputs — and the target in the class of [[Target in a Holder ball of a composition class|compositions of Hölder-smooth low-dimensional maps]]; the estimator ranges over sparse deep ReLU networks. The first statement is the upper bound: an estimator of the class whose empirical risk is within the stated gap of the minimum over the class has prediction error at most the compositional rate times the depth times a squared logarithm, and an empirical risk minimizer over the class pays only a cubed logarithm (Theorem 1, with Corollary 1).

![[A near-empirical-risk-minimum deep ReLU estimator attains the compositional rate]]

The second statement is the lower bound: when the input design has a density bounded above and below on the cube and no deeper layer adds dimensions, no estimator does better than the compositional rate uniformly over the class (Theorem 3); the upper bound of Theorem 1 is the compositional rate times the depth times a squared logarithm.

![[The compositional minimax rate is a lower bound for every estimator]]

The third statement is the comparison with a classical method: on a single-index target with a Hölder-smooth link, the wavelet series estimator of the source has worst-case prediction error at least of an order that carries the dimension, polynomially slower than the rate above (Theorem 4).

![[Wavelet series estimators are suboptimal on a single-index target]]

## Evidence and limits

The three statements come from one paper, [[schmidt2020nonparametric]], read in full; the source of every statement note is that paper, and each keeps the passage in which it states the result. The upper bound is proved through an oracle inequality for the sparse class (empirical-process bounds on covering numbers) together with an approximation construction for the composition class (Section 7); the lower bound is a multiple-testing argument that builds a family of targets from disjointly supported Hölder bumps (Section 7.3); the wavelet statement is an explicit construction of targets whose wavelet coefficients force the slow rate (Section 5, Lemma 2).

The limits are the ones the source states. The upper bound is about an estimator that nearly minimizes the empirical risk over the class: whether stochastic gradient descent keeps the gap $\Delta_n$ small is discussed only as a heuristic, through a link to spherical spin glasses (Section 2). The conditions of Theorem 1 fix the depth, the widths and the number of active parameters in terms of $n$ and the composition, and the network is sparse: the number of network parameters in a fully connected network is of the order of the sum over layers of the product of the widths of neighbouring layers, and the source says this shows that Theorem 1 requires sparse networks (Section 3, after the theorem). The lower bound needs a design with a density bounded above and below, which the upper bound does not, and it holds under the nesting condition $u_i \le \min(d_0, \ldots, d_{i-1})$; outside that regime the source says the minimax rate is hard to determine and another composition of the same function can give a faster rate (Section 3). The constants are not optimized, and the source notes that deep learning outperforms other methods only for large sample sizes, so the bounds may be spoiled for small samples by large constants (Section 3, after the theorem). The wavelet statement bounds one family of estimators — wavelet series estimators with empirical coefficients and an arbitrary truncation — and is not a minimax bound over all estimators; it does not exclude a better method outside the family (Section 5). The $\log^2 n$ factor in the upper bound the source itself calls a likely artifact of the proof (Section 3).

## Relation to other ideas

- [[Curse of dimensionality]] is the phenomenon this page escapes: the exponent $2\beta/(2\beta+d)$ of the smoothness-only rate carries the dimension, and the compositional rate replaces $d$ by the active-variable count $u_i$ of one layer. The wavelet statement is the curse in its statistical form: on the single-index target with uniform design, the wavelet rate $n^{-2\alpha/(2\alpha+d)}$ can be much slower than the network rate $n^{-2\alpha/(2\alpha+1)}$ if $d$ is large (Section 5).
- [[Approximation rates]] is the companion question of cost instead of sample size: how many parameters a network needs for a given accuracy. The proof of the upper bound uses an approximation construction for the composition class (Theorem 5) and an oracle inequality for the sparse class (Theorem 2).
- [[Compositional functions]] is the target class the hub plans a page on; the class of [[Target in a Holder ball of a composition class]] is the version of it with Hölder smoothness that the estimation theory of this page assumes.
- [[Empirical risk minimization]] is the training target the upper bound is stated against: the gap $\Delta_n$ measures how far a procedure is from the minimizer, and an empirical risk minimizer has gap zero, so under the same conditions as Theorem 1 it attains the bound of the theorem (Corollary 1).