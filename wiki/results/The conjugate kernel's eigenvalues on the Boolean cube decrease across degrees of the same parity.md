---
type: result
summary: On the Boolean cube the eigenvalues of the conjugate kernel or of the neural tangent kernel of a multilayer perceptron are nonincreasing across the even degrees and across the odd degrees separately, a weak spectral simplicity bias.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2019fine]]"
locator: "Theorem 4.1"
assumes: ["[[Uniform Boolean inputs]]"]
independent-of: [target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Conjugate kernel (definition)]]"]
about: ["[[Conjugate kernel]]"]
review: draft
---

Let $K$ be the conjugate kernel or the neural tangent kernel of a multilayer perceptron on the Boolean cube $\{-1, +1\}^{d}$. The theorem is stated for the conjugate kernel as [[Conjugate kernel (definition)]] defines it, in the [[NTK parameterization]] and in the limit of [[wide hidden layers]], where the conjugate kernel is the covariance of the Gaussian process limit; the theorem itself states no parameterization and no limit. Every Fourier monomial $\chi_{S}$ of the cube is an eigenfunction of $K$, with an eigenvalue $\mu_{|S|}$ that depends only on the degree $|S|$ of the monomial, and the eigenvalues are nonincreasing across the even degrees and across the odd degrees separately:

$$\mu_{0} \geq \mu_{2} \geq \cdots \geq \mu_{2k} \geq \cdots, \qquad \mu_{1} \geq \mu_{3} \geq \cdots \geq \mu_{2k+1} \geq \cdots.$$

This is the weak spectral simplicity bias: the eigenvalues themselves are in a nonincreasing pattern across the even and the odd degrees. This does not prevent white-noise behaviour, as in the case of the error-function conjugate kernel with large $\sigma_w^2$ and large depth: the source exhibits a 32-layer error-function network with $\sigma_w^2 = 4$ whose nonzero eigenvalues — those of the odd degrees — are all equal, so its distribution is a white noise on the space of odd functions.

```quote
Let $K$ be the CK or NTK of an MLP on a boolean cube $\text{{\char 28\relax}}^{d}$. Then the eigenvalues $\mu_{k},k=0,\ldots,d,$ satisfy

$\displaystyle\mu_{0}$ $\displaystyle\geq\mu_{2}\geq\cdots\geq\mu_{2k}\geq\cdots,$

$\displaystyle\mu_{1}$ $\displaystyle\geq\mu_{3}\geq\cdots\geq\mu_{2k+1}\geq\cdots.$
```

> [!notation]
> - $\chi_{S}$ — the Fourier monomial of the Boolean cube indexed by the set $S$ of coordinates: the product of the input coordinates in $S$.
> - $\mu_{k}$ — the eigenvalue of the kernel at the degree-$k$ Fourier monomials of the cube: every monomial $\chi_{S}$ with $|S| = k$ is an eigenfunction with the same eigenvalue.

## Proof

The source states it in Section 4 (Theorem 4.1) and proves it in Appendix J.1: the kernel is a function of the inner product of the two inputs, that function has a Taylor expansion with only nonnegative coefficients, the ordering holds for each monomial of that expansion by Lemma J.1, and each eigenvalue is a linear function of the expansion's function, so the ordering carries to the kernel. Theorem 3.2 of the source is what makes the eigenvalue depend only on the degree: on the cube every Fourier monomial $\chi_S$ is an eigenfunction of $K$ with eigenvalue $\mu_{|S|}$.

## Remarks

- The bias is weak: the eigenvalues decrease across the degrees of the same parity, but the fraction of the variance of the degree-$k$ eigenspace need not decrease with $k$, because the eigenspaces grow in dimension with $k$.
- The source shows that the bias can be as weak as possible: for the 32-layer error-function network with $\sigma_w^2 = 4$ that the source exhibits, all of its nonzero eigenvalues — those of the odd degrees — are equal, so its distribution is a white noise on the space of odd functions, and the distribution of the Boolean functions obtained by thresholding the Gaussian process samples is the uniform distribution on odd functions.
- The statement covers the conjugate kernel and the neural tangent kernel alike, and the source verifies the predicted ordering by experiments on the spectra of both on the cube.