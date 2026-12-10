---
type: result
summary: For a one-hidden-layer teacher network with a quadratic activation seen from quadratically many Gaussian samples, the Bayes-optimal error is given in closed form and falls to zero at a computed sample complexity.
rigor: heuristic
provenance: published
source: "[[maillard2024bayes]]"
locator: "Result 1 and Claim 2"
assumes: ["[[Bayes-optimal setting]]", "[[Isotropic Gaussian covariates]]", "[[Width and sample count quadratic]]"]
independent-of: [initialization, objective, algorithm]
uses: ["[[Bayes-optimal estimator]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the labels be [[teacher known up to its parameters]]: a one-hidden-layer teacher with $m$ hidden units, a quadratic activation, Gaussian inputs and additive Gaussian noise of variance $\Delta$ per hidden unit, in the limit of [[width and sample count quadratic]], with the width extensive and the sample count quadratic. The estimator is the [[bayes-optimal estimator]] of the [[bayes-optimal setting]]. Its minimum mean square error, in the rescaled units the [[bayes-optimal setting]] defines, is then given by a closed formula in $\alpha$, in the two ratios of the sizes and in $\Delta$, together with the fixed point of a pair of scalar equations, and in the noiseless case it falls to zero at a sample complexity $\alpha_{\mathrm{PR}}$ that the source computes in Appendix D.3 and relates to a count of the degrees of freedom of the teacher.

```quote
The MMSE of eq. (5) is given in the high-dimensional limit of eq. (6) by:
```

> [!notation]
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output.
> - $\alpha_{\mathrm{PR}}$ — the sample complexity at which the estimation error of the noiseless problem reaches zero.

## Derivation

The source derives the formula in two ways, in Section 4: by the replica method, which it calls heuristic but exact, and by a reduction to a matrix denoising problem whose free entropy it computes in Theorem 4.3. Two conjectures stand between the two: that the problem has the same free entropy as a Gaussian equivalent (Conjecture 4.1) and that of a matrix generalized linear model (Conjecture 4.2). A fully rigorous treatment of the original problem it leaves to an extended version of the work.

## Remarks

- The source compares the formula with the error reached by gradient descent in Section 5.3 and reports that in the noiseless case the error of randomly initialized gradient descent is close to twice the minimum mean square error, which it conjectures to be the signature of gradient descent sampling the posterior.
- The setting is a teacher that is itself a network with the activation the learner assumes, Gaussian inputs and a single hidden layer. The source lists each of these as a limit of the work, in Section 6.
- The regime is the one of [[width and sample count quadratic]] and not of [[proportional asymptotics]]: the two overlap and neither implies the other, since the sample count here is quadratic in the input dimension.
