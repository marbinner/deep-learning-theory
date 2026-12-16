---
type: framework
summary: "Predicting the limits of efficient algorithms by what polynomials of low degree in the data can detect."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> The norm of the low-degree likelihood ratio measures how well polynomials of bounded degree distinguish a planted distribution from a null distribution, and its staying bounded at a degree slightly larger than logarithmic in the problem size is the method's prediction that no polynomial-time algorithm can distinguish them.

> [!notation]
> - $D$ — the degree of the polynomial projection in the low-degree likelihood ratio, the largest total degree in the coordinates of the observation. The $D$ of $D$-wise independence is the number of coordinates up to which two marginals agree.
> - $M$ — the problem size of the graph and tensor settings the new conjecture and its refutations are stated in: the number of vertices of a graph, the number of values per mode of a tensor. The conjecture note and the assumption note name the same size $M$.

**Low-degree polynomial method** is a method for predicting the computational hardness of high-dimensional hypothesis testing. It replaces the likelihood ratio of two distributions by its projection onto polynomials of bounded degree, a quantity that can often be computed exactly, and reads the difficulty of the testing problem from whether the norm of that projection stays bounded or grows with the problem size. The statements it produces are of two kinds: unconditional statements about what degree-$D$ polynomials can do, and conjectural or conditional statements about all polynomial-time algorithms. The survey of [[kunisky2020notes]] develops the method as a simpler relative of sum-of-squares lower bounds, and the formal version of its conjecture is refuted in the real-valued case by [[holmgren2020counterexamples]].

## The idea

### A projection of the likelihood ratio

The setting is hypothesis testing between two distributions on an observation vector $Y\in\mathbb{R}^N$: a planted distribution $\mu$ and a null distribution $\nu$. The likelihood ratio $\Lambda=\mathrm{d}\mu/\mathrm{d}\nu$ is the most powerful statistic for distinguishing them, but it is typically a complicated function of the whole observation. The low-degree method truncates it to a polynomial of degree at most $D$.

![[Low-degree likelihood ratio]]

The truncation is not an arbitrary approximation: the projection is the best degree-$D$ polynomial statistic, in the sense that it maximizes the expected value under the planted distribution among all degree-$D$ polynomials normalized to have second moment one under the null.

![[The low-degree likelihood ratio is the best degree-D statistic]]

Thus the norm of $\Lambda^{\le D}$ in $L^2(\nu)$ is a single number that measures how well degree-$D$ polynomials can detect the planted distribution. If the norm stays bounded as the problem size grows, degree-$D$ polynomials cannot strongly distinguish in the particular quantitative sense of Theorem 4.3, which requires a bound on the error and gives growth at degree $2kd$; the survey states the general implication only as a question and a heuristic. If the norm diverges, the normalized projection is a degree-$D$ statistic whose expected value under the planted distribution grows without bound. The survey uses this quantity as a computational analogue of the second moment method for contiguity, and its central prediction is that a degree of order slightly larger than $\log$ of the problem size is a proxy for polynomial time.

![[Low-degree hardness prediction]]

The source states this conjecture informally and leaves the class of "sufficiently nice" distributions informal; the discussion in Section 4.2.4 of [[kunisky2020notes]] describes it as a product null, a planted distribution that is sufficiently symmetric under permutations of the coordinates, and a small additional perturbation of the planted distribution. The formal version of the conjecture, due to Hopkins, uses a specific notion of low-order independence and a specific resampling noise operator.

![[Formal low-degree conjecture]]

The source notes that the formal version uses coordinate degree, in which no monomial involves more than $D$ variables but each variable may appear to an arbitrary power, while the survey works with total polynomial degree because it simplifies the computations (Section 4.2.4 of [[kunisky2020notes]]). The two choices give lower bounds of different formal strength, and the source is not aware of a natural problem in which the distinction matters.

The graph-valued, polynomial-time form of the conjecture, with a uniform null and the resampling noise operator, is stated as Conjecture 1.1 of [[mao2026polynomial]] and is refuted there.

![[Polynomial-time low-degree conjecture]]

Its refutation builds a permutation-invariant planted distribution on graphs whose low-degree advantage against the uniform null is exactly zero through a superlogarithmic degree, which a rank test distinguishes from the null after resampling in polynomial time.

![[Polynomial-time rank test refutes the polynomial-time low-degree conjecture]]

A predecessor refutes the quasi-polynomial-time form of the same conjecture in the tensor setting, with a Reed–Solomon list-decoding counterexample whose distinguishing time is quasi-polynomial rather than polynomial.

![[Quasi-polynomial distinguisher refutes the low-degree conjecture]]

### Computing the norm

The additive Gaussian noise model is the setting in which the low-degree likelihood ratio can be computed in closed form.

![[Additive Gaussian noise model]]

In this model the likelihood ratio is the expectation over the signal of the exponential of a function of the signal and the observation, and its projection onto degree-$D$ polynomials can be expanded in the multivariate Hermite basis of the Gaussian null distribution. Summing the squared coefficients gives an expression in terms of two independent draws of the signal.

![[Squared norm of the low-degree likelihood ratio under additive Gaussian noise]]

The expectation is the degree-$D$ truncation of $\exp\langle\Xi^1,\Xi^2\rangle$: the sum runs over degrees $j\le D$, so the formula makes the dependence on the degree explicit. The survey applies this identity to the spiked tensor model (Section 3.1) and to the spiked Wigner model (Section 3.2).

## A worked example

The order-$k$ spiked tensor model is the survey's main illustration of a smooth tradeoff between the degree and the signal strength. The observation is a tensor of order $k$ in dimension $d$, with $N=d^k$ entries, formed from a rank-one signal and independent Gaussian noise. The survey focuses on the Rademacher prior for the spike vector.

![[Rademacher spike prior in a spiked tensor model]]

Applying the formula for the squared norm of the low-degree likelihood ratio to two independent Rademacher spikes gives two regimes separated by a curve in the degree and the signal-to-noise parameter.

![[Low-degree likelihood ratio of the spiked tensor model has a degree-signal tradeoff]]

The two parts of the theorem have different readings. Below the curve, the norm stays bounded; above it, the norm diverges. The survey reads this as a prediction that degree-$D$ polynomials fail or succeed to distinguish, but that implication is heuristic and is proved only in the quantitative sense of Theorem 4.3. At fixed degree $D=O(1)$, the curve is at $\beta$ of order $d^{-k/4}$: this is the threshold of the known polynomial-time algorithms for the spiked tensor model, such as tensor unfolding, and of the sum-of-squares lower bounds for the model (Section 3.1 of [[kunisky2020notes]]). The same theorem keeps the degree as a parameter, and solving the curve for the degree at a fixed signal-to-noise parameter gives a critical degree $D$ of order $(\beta\,d^{k/4})^{-4/(k-2)}$. Reading a degree-$D$ polynomial as a proxy for a $d^{O(D)}$-time algorithm, as the survey proposes, turns the curve into a prediction of the subexponential tradeoff between running time and statistical power: weaker signals are detectable only at higher degrees. For $k=2$, the spiked Wigner model, the survey treats the transition separately and reports a sharp threshold rather than a smooth tradeoff (Section 3.2 of [[kunisky2020notes]]).

The survey says the prediction agrees with previously established statistical-versus-computational tradeoffs in the spiked tensor model: polynomial-time distinguishing algorithms exist when $\beta$ is much larger than $d^{-k/4}$, and sum-of-squares lower bounds suggest that no polynomial-time algorithm exists when it is much smaller (Section 3.1 of [[kunisky2020notes]]). The model itself is the one on [[Tensor PCA]], and the statement above is the low-degree computation behind that comparison.

## What it has explained

**A single computation for many high-dimensional problems.** The survey reports that the low-degree method has been carried out on planted clique, community detection in the stochastic block model, the spiked tensor model, the spiked Wishart model and sparse PCA, and that in these problems it gives the widely believed computational thresholds, including both sharp threshold behavior and smooth tradeoffs between subexponential runtime and statistical power (Section 4.2.5 of [[kunisky2020notes]]). It also reports that the method is a simpler relative of sum-of-squares lower bounds: the low-degree method emerged from investigating the simpler condition that the norm of the low-degree likelihood ratio be bounded, and no average-case problem is known on which the two methods give different predictions (Section 4.2.2 of [[kunisky2020notes]]).

**Formal connections to restricted classes of algorithms.** The survey proves that, when the null distribution is i.i.d. Gaussian or Rademacher and the planted distribution is absolutely continuous with respect to it, a degree-$d$ polynomial that distinguishes the two distributions with a quantitative bound on its error forces the norm of the low-degree likelihood ratio at degree $2kd$ to grow, and that a polynomial-size spectral method whose matrix entries are degree-$d$ polynomials and which satisfies the same kind of error bound also forces the norm to grow (Theorems 4.3 and 4.4 of [[kunisky2020notes]]). The second statement explains the choice of logarithmic degree in the low-degree conjecture: a polynomial-time spectral method corresponds to a polynomial of degree of order $\log$, and boundedness of the norm at degree $\omega(\log)$ rules out such methods with failure probability smaller than any inverse polynomial (Section 4.2.3 of [[kunisky2020notes]]).

**A lower bound for learning a multi-index model.** The framework has been applied to a supervised model, where the testing problem is built from the leap decomposition of a Gaussian multi-index model.

![[Low-degree polynomials detect a Gaussian multi-index model at the leap exponent]]

The theorem says that no degree-$D$ polynomial test with $D=O(\log^2 d)$ weakly separates the two hypotheses from fewer than a power of the dimension samples. It is a statement about low-degree tests, and the source presents it as a step towards ruling out all noise-tolerant polynomial-time algorithms (Section 3 of [[damian2025generative]]). It sits beside the statistical-query lower bound for the Gaussian single-index model on [[Computational-statistical gaps]] and [[Statistical query lower bounds]]; the source also cites known statistical-query lower bounds for the multi-index setting.

**Heuristic evidence for recovery.** The survey argues that low-degree evidence that hypothesis testing is hard also suggests that non-trivial recovery is hard, because the testing and recovery thresholds coincide for several models and because the same spectral methods usually succeed at both; it also states that there is no formal connection in either direction between testing and recovery, and that some situations have different thresholds (Section 4.2.6 of [[kunisky2020notes]]).

## Where it stops working

**The formal conjecture is false in the real-valued case.** The formal low-degree conjecture of [[Formal low-degree conjecture]] is refuted for real-valued observations by [[holmgren2020counterexamples]]. Two definitions enter its statement: the low-order marginal condition on the planted distribution and the noise operator applied to it.

![[D-wise independence]]

![[Resampling noise operator]]

The counterexample takes the null distribution to be uniform on the unit cube and builds a permutation-invariant planted distribution from an error-correcting code.

![[Uniform observation on the unit cube]]

![[Real-valued counterexample to the formal low-degree conjecture]]

The construction exploits the specifics of the resampling noise operator: a single real coordinate can encode a large block of data, and the operator that redraws a small fraction of the coordinates leaves many such blocks untouched (Remark 3.3 of [[holmgren2020counterexamples]]). The counterexample is permutation-invariant and exactly $\Omega(N)$-wise independent, so it refutes an even weaker statement than the formal conjecture, which asks only for $(\log N)^{1+\Omega(1)}$-wise almost independence (Remark 3.2 of [[holmgren2020counterexamples]]). The paper also gives a binary counterexample when the symmetry assumption is dropped, showing that permutation invariance cannot be removed from the conjecture (Theorem 3.4 of [[holmgren2020counterexamples]]), and it proposes modifying the real-valued conjecture by using a noise operator that applies a small amount of noise to every coordinate, a modification the paper does not refute (Remark 3.3 of [[holmgren2020counterexamples]]). The authors state that the counterexamples do not undermine the low-degree framework for computational lower bounds, but clarify the class of problems to which it applies (Abstract of [[holmgren2020counterexamples]]).

**The polynomial-time form is false too, with resampling.** The conjecture of [[Low-degree hardness prediction]] predicts that a bounded low-degree norm rules out every polynomial-time strong distinguisher; the graph-valued, polynomial-time form of the same prediction, stated with a uniform null and the resampling noise operator as Conjecture 1.1 of [[mao2026polynomial]], is refuted by [[Polynomial-time rank test refutes the polynomial-time low-degree conjecture]]: a Reed–Muller-based planted distribution fools polynomials through a superlogarithmic degree, yet a rank test over the field with two elements distinguishes its resampling from the uniform null in time linear in the input size. The construction uses the algebraic structure of Reed–Muller codes, which survives the resampling, and the source writes that a valid general conjecture must impose an additional condition that excludes such structure when it remains detectable after noise, and leaves finding natural conditions that do so open (Section 4 of [[mao2026polynomial]]). The conjectured running-time scale in the tensor setting was refuted earlier by [[Quasi-polynomial distinguisher refutes the low-degree conjecture]], whose distinguisher runs in time $M^{O(\log^{1/(J-1)}M)}$, quasi-polynomial rather than polynomial, and whether it can be brought down to polynomial time the paper leaves open; together the two results refute the two forms of the conjecture that have been stated — the tensor form at the running-time scale $M^{D/\mathrm{polylog}(M)}$ and the graph form at polynomial time — while a rotation-invariant non-product example with a largest-eigenvalue distinguisher goes against the conventional wisdom that simple spectral methods are captured by polylogarithmic-degree polynomials (Theorem 1.6 of [[buhai2025quasipolynomial]]).

**The prediction fails for non-robust algorithms.** The survey records an important counterexample, XOR-SAT: random 3-XOR-SAT is solvable in polynomial time by Gaussian elimination over the field with two elements, yet for a certain range of the number of constraints the low-degree method predicts that distinguishing a random formula from a planted one is computationally hard (Section 4.2.1 of [[kunisky2020notes]]). The survey explains the discrepancy by noting that Gaussian elimination is brittle, in that it does not survive even a tiny amount of noise, and that the low-degree method is expected to capture robust hypothesis testing; it notes that sum-of-squares lower bounds, statistical-query lower bounds and the cavity method make the same incorrect prediction for this problem (Section 4.2.1 of [[kunisky2020notes]]).

**The link to polynomial time is conjectural.** What is proved unconditionally is a statement about degree-$D$ polynomials. The step from a bounded norm at a degree of order $\log$ to the absence of any polynomial-time algorithm is the low-degree conjecture, which is stated informally for "sufficiently nice" distributions and whose formal version is refuted in the real-valued case. The positive results relating the norm to algorithms (Theorems 4.3 and 4.4 of [[kunisky2020notes]]) require an explicit quantitative bound on the error probability and rule out only the particular low-degree polynomial or spectral methods they concern, not every polynomial-time algorithm. The survey also notes that testing and recovery need not have the same threshold, even though they often do (Section 4.2.6 of [[kunisky2020notes]]).

**The degree notion matters, and the evidence is empirical.** The formal conjecture uses coordinate degree while the survey uses total polynomial degree, and the two are not known to coincide on natural problems (Section 4.2.4 of [[kunisky2020notes]]). The survey's evidence that the method gives the correct predictions is, in its own words, that the calculation has been carried out on many problems and seems to always give the correct predictions (Section 4.2.5 of [[kunisky2020notes]]); it is a record of agreement, not a theorem. The lower bound for the Gaussian multi-index model is a lower bound for degree-$D$ polynomial tests with $D=O(\log^2 d)$, and the source leaves open the extension to all noise-tolerant polynomial-time algorithms (Section 3 of [[damian2025generative]]).

## See also

- [[Computational-statistical gaps]] for the comparison of statistical and computational rates that the lower bounds set from below.
- [[Statistical query lower bounds]] for the other restricted class of algorithms that yields lower bounds of the same kind.
- [[Tensor PCA]] for the model system of the worked example.
