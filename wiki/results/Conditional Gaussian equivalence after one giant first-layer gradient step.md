---
type: result
summary: After one giant first-layer gradient step on a multi-index Gaussian target, trained features have the same limiting training and test errors as conditional Gaussian features with matching conditional moments.
rigor: proved
kind: theorem
provenance: published
source: "[[dandi2023how]]"
locator: "Theorem 10; full statement in Appendix C.2, Theorem 4"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Sample size and width of the same order as the input dimension]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Multi-index teacher with a finite number of directions]]", "[[Symmetric uniform initialization of a two-layer network]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[One full-batch gradient step then ridge regression on a fresh batch]]", "[[Bounded second-layer minimizer]]"]
shows: ["[[Conditional Gaussian equivalence]]"]
quantity: ["[[Population risk]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

In the regime with $n, m = \Theta(d)$, isotropic Gaussian inputs, a smooth zero-mean multi-index teacher with a finite number of orthonormal directions whose first Hermite coefficient vector is nonzero, symmetric uniform initialization, a smooth centered activation with nonzero linear Hermite coefficient, and a full-batch first-layer gradient step of size $\eta = \Theta(m)$ followed by ridge regression on a fresh batch, the trained conjugate-kernel features are [[Conditional Gaussian equivalence|conditionally Gaussian equivalent]] to the conditional linear equivalent features. Concretely, the sample label-input correlation vector projected on the target subspace converges in probability to the target's first Hermite coefficient vector, and, under the bounded second-layer minimizer condition, the training and generalization errors of ridge regression on the trained features converge in distribution to those on the conditional Gaussian features with the same conditional mean and covariance given the projection on the learned direction and the same correlation with the orthogonal component of the input. The comparison is for the full range of ridge penalties and gives the proportional case with exponents one of [[Conjecture on the limiting test error after learning a subspace of a multi-index target]].

```quote
Assume that $n,p=\Theta(d)$, and that the vector $\bm{v}^{\star}=C_{1}(f^{*})$ defined in Theorem 5 is nonzero. Then, the sequence of vectors $\bm{v}_{n}=\frac{1}{n}\sum_{i=1}^{n}y_{i}{\boldsymbol{z}}_{i}\in\mathbb{R}^{d}$ satisfy:

- (i)

As $n,d\rightarrow\infty$, $P_{V^{\star}}\bm{v}\overset{\mathbb{P}}{\longrightarrow}\bm{v}^{\star}$.

- (ii)

Under Assumption 6, the training and generalization errors obtained through the minimization of the objective (26) for training distribution defined by feature maps $\phi_{\text{CK}}(\bm{z})$ converge in distribution to the corresponding training and generalization errors for features $\phi_{\text{CL}}(\bm{z};\bm{v})$.
```

## Remarks

- The main text states Theorem 10 informally; the full statement with Assumption 6 is Theorem 4 of Appendix C.2. The source notes that the standard unconditional Gaussian equivalence fails after a large step and replaces it with a conditional one-dimensional central limit theorem (Appendix C.3, Lemma 5).
- The source says the result implies [[Conjecture on the limiting test error after learning a subspace of a multi-index target]] for the proportional scaling with both exponents equal to one, and proves the corollary that only the linear part in the subspace orthogonal to the learned direction can be learned (Corollary 11).
- The source writes the width as `p` and the learned direction as `\bm{v}`; this note writes $m$ and $u$, the learned direction of [[Conditional Gaussian equivalence]]. Its Assumption 2 uses a fresh batch at each first-layer step, and here only one step is taken.
- The source's Theorem 5 assumes that the relevant Hermite coefficient of the student activation is nonzero (here the first, since the target's first Hermite coefficient is nonzero); this is the nonzero linear Hermite coefficient condition of [[Smooth centered activation with nonzero linear Hermite coefficient]]. The teacher's first Hermite coefficient vector is also assumed nonzero, which is not part of [[Multi-index teacher with a finite number of directions]] and is stated explicitly here.
